use criterion::{criterion_group, criterion_main, Criterion, BenchmarkId};
use std::process::Command;

fn bench_grep_tools(c: &mut Criterion) {
    let mut group = c.benchmark_group("Grep Comparison");
    
    group.sample_size(10);
    group.measurement_time(std::time::Duration::from_secs(60));

    let pattern = "true";
    let target_dir = "./linux";

    // Benchmarking the implementation
    group.bench_function("my_grep", |b| {
        b.iter(|| {
            Command::new("./target/release/rj-grep")
                .arg(pattern)
                .arg(target_dir)
                .output()
                .expect("failed to execute rj-grep"); 
        })
    });

    // Benchmark ripgrep
    group.bench_function("ripgrep", |b| {
        b.iter(|| {
            Command::new("rg")
                .arg(pattern)
                .arg(target_dir)
                .output()
                .expect("failed to execute ripgrep")
        })
    });

    // Benchmark grep
    group.bench_function("grep", |b| {
        b.iter(|| {
            Command::new("grep")
                .arg(pattern)
                .arg(target_dir)
                .output()
                .expect("failed to execute grep")
        })
    });

    group.finish();
}

// Custom configuration for the Criterion runner
fn configure_criterion() -> Criterion {
    Criterion::default()
        .configure_from_args()
}

criterion_group! {
    name = benches;
    config = configure_criterion();
    targets = bench_grep_tools
}
criterion_main!(benches);