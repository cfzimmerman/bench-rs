use btree_addrs::Sample;
use criterion::BenchmarkId;
use criterion::Criterion;
use criterion::criterion_group;
use criterion::criterion_main;
use rand::SeedableRng;
use rand::rngs::StdRng;

fn bench(c: &mut Criterion) {
    for (addr_ct, selectivity) in [
        (100, 1. / 32.),
        (1000, 1. / 32.),
        (1000, 1. / 256.),
        (10_000, 1. / 32.),
        (10_000, 1. / 256.),
    ] {
        let mut rng = StdRng::seed_from_u64(addr_ct);
        let sample = Sample::new(&mut rng, addr_ct as usize, selectivity);
        let mut group = c.benchmark_group(format!("size={addr_ct};selectivity={selectivity}"));

        // The benchmark intentionally includes heap allocation to match
        // the expected use case more faithfully.
        group.bench_function(BenchmarkId::new("all", addr_ct), |b| {
            b.iter(|| sample.iter_all().collect::<Vec<_>>())
        });
        group.bench_function(BenchmarkId::new("index", addr_ct), |b| {
            b.iter(|| sample.iter_index().collect::<Vec<_>>())
        });
        group.finish();
    }
}

criterion_group!(benches, bench);
criterion_main!(benches);
