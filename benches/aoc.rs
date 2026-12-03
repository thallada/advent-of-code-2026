use std::{fs::File, path::Path};

use criterion::{Criterion, criterion_group, criterion_main, profiler::Profiler};
use pprof::ProfilerGuard;

const PPROF_SAMPLING_FREQ_HZ: i32 = 997;

/// Flamegraph profiler for `--profile-time`. pprof's built-in criterion
/// integration is pinned to criterion 0.5, so we implement 0.8's trait ourselves.
#[derive(Default)]
struct FlamegraphProfiler {
    guard: Option<ProfilerGuard<'static>>,
}

impl Profiler for FlamegraphProfiler {
    fn start_profiling(&mut self, _id: &str, _dir: &Path) {
        self.guard = Some(ProfilerGuard::new(PPROF_SAMPLING_FREQ_HZ).unwrap());
    }

    fn stop_profiling(&mut self, _id: &str, dir: &Path) {
        if let Some(guard) = self.guard.take() {
            std::fs::create_dir_all(dir).unwrap();
            let file = File::create(dir.join("flamegraph.svg")).unwrap();
            guard.report().build().unwrap().flamegraph(file).unwrap();
        }
    }
}

macro_rules! bench_days {
    ($($day_num:literal => $day_mod:ident),* $(,)?) => {
        $(
            mod $day_mod {
                use super::*;
                use aoc::$day_mod;

                pub fn part1(c: &mut Criterion) {
                    c.bench_function(concat!(stringify!($day_mod), " part1"), |b| {
                        b.iter(|| $day_mod::part1(std::hint::black_box($day_mod::INPUT)))
                    });
                }

                pub fn part2(c: &mut Criterion) {
                    c.bench_function(concat!(stringify!($day_mod), " part2"), |b| {
                        b.iter(|| $day_mod::part2(std::hint::black_box($day_mod::INPUT)))
                    });
                }
            }
        )*

        criterion_group! {
            name = benches;
            config = Criterion::default().with_profiler(FlamegraphProfiler::default());
            targets = $($day_mod::part1, $day_mod::part2),*
        }
        criterion_main!(benches);
    };
}

aoc::all_days!(bench_days);
