//! RocksDB as Restate's partition stores set it up, at c9ec13e60.
//!
//! One database holds a column family for each partition, or each partition has a database of its
//! own, as with Restate's `use_multi_db_layout`. Nothing goes to a write-ahead log.
//! Left out: the listener and the table property that track which record is durable, and logging.

use std::fs;
use std::ops::Range;
use std::path::Path;
use std::sync::Arc;
use std::thread;

use rocksdb::compaction_filter::Decision;
use rocksdb::statistics::{StatsLevel, Ticker};
use rocksdb::{
    AsColumnFamilyRef, BlockBasedOptions, Cache, ColumnFamilyDescriptor, DB, DBCompactionStyle,
    DBCompressionType, Env, HyperClockCacheOptions, IterateBounds, MemoryAllocator, MergeOperands,
    Options, PrefixRange, RateLimiter, RateLimiterMode, ReadOptions, WaitForCompactOptions,
    WriteBatchWithIndex, WriteBufferManager, WriteOptions,
};

use crate::engine::{Digest, Engine, Failure};
use crate::gauge;
use crate::script::Kind;

const MIB: usize = 1 << 20;
const PREFIX_BYTES: usize = 20;
const LEVEL_0_FILES: usize = 2;

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub partitions: usize,
    /// For memtables, blocks, indexes and filters of all partitions.
    pub memory_bytes: usize,
    /// The part of `memory_bytes` that memtables may take.
    pub memtable_bytes: usize,
    pub is_compressed: bool,
    pub layout: Layout,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Layout {
    Shared,
    /// A database for each partition. Together they have the threads of a shared one.
    Split,
    /// The same, with the threads that Restate starts.
    SplitWithFewThreads,
}

/// The database that all partitions share, or a database for each.
pub struct Shared {
    databases: Vec<(DB, Options)>,
}

/// What all databases of a node share.
struct Node {
    cache: Cache,
    memtables: WriteBufferManager,
    limiter: RateLimiter,
    env: Env,
    flushes: i32,
    compactions: i32,
}

fn merge(_key: &[u8], value: Option<&[u8]>, operands: &MergeOperands) -> Option<Vec<u8>> {
    let mut operands = operands.iter();
    let first = match value {
        Some(value) => value.to_vec(),
        None => operands.next()?.to_vec(),
    };
    Some(operands.fold(first, |sum, operand| gauge::sum(&sum, operand)))
}

fn filter(_level: u32, key: &[u8], value: &[u8]) -> Decision {
    if gauge::keep(key, value) {
        Decision::Keep
    } else {
        Decision::Remove
    }
}

impl Node {
    fn new(settings: &Settings) -> Result<Node, Failure> {
        let mut cache = HyperClockCacheOptions::new(settings.memory_bytes, 0);
        cache.set_memory_allocator(&MemoryAllocator::new_jemalloc_nodump()?);
        let cache = Cache::new_hyper_clock_cache_opts(&cache);
        let memtables = WriteBufferManager::new_write_buffer_manager_with_cache(
            settings.memtable_bytes,
            false,
            cache.clone(),
        );
        let rate = 7 << 30;
        let limiter = RateLimiter::new(rate, 100_000, 10, RateLimiterMode::KWritesOnly, true);

        // The shares of a node that runs partitions but neither log nor metadata servers.
        let cpus = thread::available_parallelism()?.get();
        let flushes = cpus.div_ceil(4);
        let compactions = (cpus - flushes).max(2);
        // Opening a database only adds threads until its own limits are met, and the limits of a
        // split one are 1.
        let (flushing, compacting) = match settings.layout {
            Layout::Shared | Layout::Split => (flushes, compactions),
            Layout::SplitWithFewThreads => (2, 1),
        };
        let mut env = Env::new()?;
        env.set_high_priority_background_threads(flushing as i32);
        env.set_low_priority_background_threads(compacting as i32);
        Ok(Node {
            cache,
            memtables,
            limiter,
            env,
            flushes: flushes as i32,
            compactions: compactions as i32,
        })
    }
}

fn database_options(node: &Node, layout: Layout) -> Options {
    let mut o = Options::default();
    o.set_env(&node.env);
    o.set_shared_ratelimiter(&node.limiter);
    o.create_if_missing(true);
    o.create_missing_column_families(true);
    o.set_error_if_exists(true);
    o.set_write_buffer_manager(&node.memtables);
    o.set_avoid_unnecessary_blocking_io(true);
    o.set_level_compaction_dynamic_level_bytes(true);
    o.set_table_cache_num_shard_bits(6);
    o.set_skip_stats_update_on_db_open(true);
    o.enable_statistics();
    o.set_statistics_level(StatsLevel::ExceptDetailedTimers);
    o.set_compaction_readahead_size(2_000_000);
    o.set_keep_log_file_num(1);
    o.set_max_subcompactions(1);
    o.set_soft_pending_compaction_bytes_limit(512 << 30);
    o.set_hard_pending_compaction_bytes_limit(2 << 40);
    o.set_writable_file_max_buffer_size(MIB as u64);
    o.set_max_open_files(-1);

    let (flushes, compactions) = match layout {
        Layout::Shared => (node.flushes, node.compactions),
        Layout::Split | Layout::SplitWithFewThreads => (1, 1),
    };
    #[allow(deprecated)]
    {
        o.set_max_background_flushes(flushes);
        o.set_max_background_compactions(compactions);
    }
    o
}

fn partition_options(settings: &Settings, cache: &Cache) -> Options {
    let mut blocks = BlockBasedOptions::default();
    blocks.set_bloom_filter(10.0, true);
    blocks.set_format_version(6);
    blocks.set_optimize_filters_for_memory(true);
    blocks.set_index_block_restart_interval(4);
    blocks.set_cache_index_and_filter_blocks(true);
    blocks.set_pin_l0_filter_and_index_blocks_in_cache(true);
    blocks.set_block_size(64 << 10);
    blocks.set_block_cache(cache);
    blocks.set_whole_key_filtering(true);

    let mut o = Options::default();
    o.set_optimize_filters_for_hits(true);
    o.set_block_based_table_factory(&blocks);
    o.set_merge_operator("Gauge", merge, |key, value, operands| {
        merge(key, value, operands)
    });
    o.set_max_successive_merges(0);
    o.set_compaction_filter("Gauge", filter);
    o.add_compact_on_deletion_collector_factory_min_file_size(50_000, 30_000, 0.5, 32 << 20);
    o.set_capped_prefix_extractor(PREFIX_BYTES);
    o.set_memtable_prefix_bloom_ratio(0.2);
    o.set_memtable_whole_key_filtering(true);
    o.set_num_levels(7);
    o.set_compaction_style(DBCompactionStyle::Level);
    let (upper, bottommost) = if settings.is_compressed {
        (DBCompressionType::Lz4, DBCompressionType::Zstd)
    } else {
        (DBCompressionType::None, DBCompressionType::None)
    };
    o.set_compression_per_level(&[upper, upper]);
    o.set_bottommost_compression_type(bottommost);

    const FILE_BYTES: usize = 64 * MIB;
    let budget = settings.memtable_bytes / settings.partitions;
    let buffers = budget.div_ceil(FILE_BYTES).max(3);
    let buffer_bytes = budget.div_ceil(buffers).max(64 << 10);
    let file_bytes = buffer_bytes.max(FILE_BYTES);
    o.set_write_buffer_size(buffer_bytes);
    o.set_max_write_buffer_number(buffers as i32);
    o.set_min_write_buffer_number_to_merge(2);
    o.set_level_zero_file_num_compaction_trigger(LEVEL_0_FILES as i32);
    o.set_level_zero_slowdown_writes_trigger(1 << 30);
    o.set_level_zero_stop_writes_trigger(1 << 30);
    o.set_target_file_size_base(file_bytes as u64);
    o.set_max_bytes_for_level_base((buffer_bytes * 2 * LEVEL_0_FILES) as u64);
    o.set_max_compaction_bytes(25 * file_bytes as u64);
    o.set_soft_pending_compaction_bytes_limit(512 << 30);
    o.set_hard_pending_compaction_bytes_limit(2 << 40);
    o
}

fn name(partition: usize) -> String {
    format!("data-{partition}")
}

impl Shared {
    pub fn create(dir: &Path, settings: &Settings) -> Result<Arc<Shared>, Failure> {
        let node = Node::new(settings)?;
        let family = |partition| {
            let options = partition_options(settings, &node.cache);
            ColumnFamilyDescriptor::new(name(partition), options)
        };
        let open = |dir: &Path, partitions: Range<usize>| -> Result<_, Failure> {
            let options = database_options(&node, settings.layout);
            let db = DB::open_cf_descriptors(&options, dir, partitions.map(family))?;
            Ok((db, options))
        };
        let databases = if settings.layout != Layout::Shared {
            fs::create_dir_all(dir)?;
            (0..settings.partitions)
                .map(|i| open(&dir.join(format!("db-{i}")), i..i + 1))
                .collect::<Result<_, _>>()?
        } else {
            vec![open(dir, 0..settings.partitions)?]
        };
        Ok(Arc::new(Shared { databases }))
    }

    fn database(&self, partition: usize) -> &DB {
        // Either there is one for each, or one for all.
        &self.databases[partition.min(self.databases.len() - 1)].0
    }

    /// What RocksDB counted, as rows of a table. In bytes, except for times.
    pub fn counters(&self) -> Vec<(&'static str, u64)> {
        let ticker = |ticker: Ticker| {
            let counts = self.databases.iter();
            counts
                .map(|(_, options)| options.get_ticker_count(ticker))
                .sum()
        };
        vec![
            ("flushed bytes", ticker(Ticker::FlushWriteBytes)),
            ("compaction read bytes", ticker(Ticker::CompactReadBytes)),
            (
                "compaction written bytes",
                ticker(Ticker::CompactWriteBytes),
            ),
            ("write stall microseconds", ticker(Ticker::StallMicros)),
            ("block cache hits", ticker(Ticker::BlockCacheHit)),
            ("block cache misses", ticker(Ticker::BlockCacheMiss)),
        ]
    }

    /// Everything else that RocksDB has to say.
    pub fn statistics(&self, partitions: usize) -> String {
        let statistics = self.databases.iter();
        let mut text: String = statistics
            .filter_map(|(_, options)| options.get_statistics())
            .collect();
        for partition in 0..partitions {
            let db = self.database(partition);
            let family = db.cf_handle(&name(partition)).expect("opened with it");
            let stats = db.property_value_cf(&family, "rocksdb.cfstats");
            text.push_str(&stats.ok().flatten().unwrap_or_default());
        }
        text
    }
}

pub struct Rocks {
    shared: Arc<Shared>,
    partition: usize,
    name: String,
    batch: WriteBatchWithIndex,
    unlogged: WriteOptions,
    reading: ReadOptions,
}

impl Rocks {
    pub fn new(shared: Arc<Shared>, partition: usize) -> Rocks {
        let mut unlogged = WriteOptions::default();
        unlogged.disable_wal(true);
        Rocks {
            shared,
            partition,
            name: name(partition),
            batch: WriteBatchWithIndex::new(0, true),
            unlogged,
            reading: ReadOptions::default(),
        }
    }

    fn family(&self) -> impl AsColumnFamilyRef + '_ {
        let family = self.db().cf_handle(&self.name);
        family.expect("opened with it")
    }

    fn db(&self) -> &DB {
        self.shared.database(self.partition)
    }
}

impl Engine for Rocks {
    fn begin(&mut self) -> Result<(), Failure> {
        self.batch.clear();
        Ok(())
    }

    fn get(&mut self, key: &[u8], seen: &mut Digest) -> Result<(), Failure> {
        let (db, family) = (self.db(), self.family());
        let value = self
            .batch
            .get_pinned_from_batch_and_db_cf(db, &family, key, &self.reading)?;
        match value {
            Some(value) if gauge::keep(key, &value) => seen.value(&value),
            _ => seen.nothing(),
        }
        Ok(())
    }

    fn scan(&mut self, prefix: &[u8], seen: &mut Digest) -> Result<(), Failure> {
        let mut reading = ReadOptions::default();
        let is_long = prefix.len() >= PREFIX_BYTES;
        reading.set_prefix_same_as_start(is_long);
        reading.set_total_order_seek(!is_long);
        let bounds = PrefixRange(prefix).into_bounds();
        reading.set_iterate_range(bounds.0.unwrap_or_default()..bounds.1.unwrap_or(vec![0xff]));
        let family = self.family();
        let base = self.db().raw_iterator_cf_opt(&family, reading);
        let mut pairs = self.batch.iterator_with_base_cf(base, &family);
        pairs.seek(prefix);
        while let Some((key, value)) = pairs.item() {
            if !key.starts_with(prefix) {
                break;
            }
            if gauge::keep(key, value) {
                seen.pair(key, value);
            }
            pairs.next();
        }
        Ok(pairs.status()?)
    }

    fn write(&mut self, kind: Kind, key: &[u8], value: &[u8]) {
        let db = self.shared.database(self.partition);
        let family = db.cf_handle(&self.name).expect("opened with it");
        match kind {
            Kind::Put => self.batch.put_cf(&family, key, value),
            Kind::Merge => self.batch.merge_cf(&family, key, value),
            Kind::Delete => self.batch.delete_cf(&family, key),
            Kind::SingleDelete => self.batch.single_delete_cf(&family, key),
            Kind::Get | Kind::Scan => unreachable!("not a write"),
        }
    }

    fn end_record(&mut self) {}

    fn commit(&mut self) -> Result<(), Failure> {
        Ok(self.db().write_wbwi_opt(&self.batch, &self.unlogged)?)
    }

    fn settle(&mut self) -> Result<(), Failure> {
        self.db().flush_cf(&self.family())?;
        Ok(self
            .db()
            .wait_for_compact(&WaitForCompactOptions::default())?)
    }
}
