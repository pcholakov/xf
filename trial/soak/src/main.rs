//! Runs two replicas of a store for days on one machine, and checks everything that can be checked.
//! See README.md.

mod cases;
mod check;
mod files;
mod gauge;
mod life;
mod limits;
mod model;
mod profile;
mod short;
mod state;
mod supervise;

use std::collections::HashMap;
use std::process::exit;

/// `name=value` arguments.
pub struct Args(HashMap<String, String>);

impl Args {
    fn text(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(String::as_str)
    }

    fn need(&self, name: &str) -> &str {
        self.text(name)
            .unwrap_or_else(|| usage(&format!("{name}= is missing")))
    }

    fn number(&self, name: &str, otherwise: u64) -> u64 {
        self.text(name).map_or(otherwise, |t| {
            t.parse()
                .unwrap_or_else(|_| usage(&format!("{name}={t} is not a number")))
        })
    }
}

fn usage(problem: &str) -> ! {
    eprintln!("{problem}\nusage: xf-soak run a=DIR b=DIR state=DIR minutes=N [name=value...]");
    exit(2);
}

fn main() {
    let mut words = std::env::args().skip(1);
    let mode = words.next().unwrap_or_default();
    let pairs = words.map(|word| match word.split_once('=') {
        Some((name, value)) => (name.to_string(), value.to_string()),
        None => usage(&format!("{word} is not name=value")),
    });
    let args = Args(pairs.collect());
    match mode.as_str() {
        "run" => supervise::run(&args),
        "life" => life::run(&args),
        "profile" => profile::run(&args),
        "measure" => profile::measure(&args),
        "cases" => cases::run(&args),
        "short" => short::run(&args),
        _ => usage("no such mode"),
    }
}
