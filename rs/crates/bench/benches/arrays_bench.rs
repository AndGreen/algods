use criterion::{criterion_group, criterion_main, Criterion, black_box};

fn bench_example(c: &mut Criterion) {
    c.bench_function("sum_1e5", |b| {
        let v: Vec<i32> = (0..100_000).collect();
        b.iter(|| v.iter().fold(0i64, |acc, &x| acc + x as i64));
    });
}

criterion_group!(benches, bench_example);
criterion_main!(benches);
