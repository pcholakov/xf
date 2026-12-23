# LazyFS, a file system that forgets on command what was never synced. See crash.sh.
FROM buildpack-deps:trixie
RUN sed -i 's#http://#https://#' /etc/apt/sources.list.d/debian.sources && apt-get update \
    && apt-get install -y --no-install-recommends cmake libfuse3-dev fuse3
RUN git clone https://github.com/dsrhaslab/lazyfs /lazyfs && cd /lazyfs \
    && git checkout 3edad01aa936b81fed9bd64e47e725fc5ef6c977
RUN cd /lazyfs/libs/libpcache && ./build.sh && cd /lazyfs/lazyfs && ./build.sh
RUN echo user_allow_other >> /etc/fuse.conf
