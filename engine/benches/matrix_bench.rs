use criterion::{black_box, criterion_group, criterion_main, Criterion};
// Swap `engine` for whatever your library crate name is!
use engine::Matrix; 

fn bench_lu_decomposition(c: &mut Criterion) {
    // 1. Setup Phase: Create a chunky 50x50 matrix to test
    let size = 50;
    let mut data = vec![0.0; size * size];
    for i in 0..(size * size) {
        // Just filling it with pseudo-random math so it isn't singular
        data[i] = ((i % 7) as f64) + 1.1; 
    }
    let original = Matrix::from_vec(data, size, size);

    // 2. The Benchmark Phase
    c.bench_function("LU Decompose 50x50", |b| {
        b.iter(|| {
            // We clone inside the benchmark loop because LU mutates the matrix,
            // and Criterion runs this loop thousands of times.
            let mut m = original.clone();
            
            // black_box tells the compiler NOT to optimize this away
            black_box(m.lu_decompose());
        })
    });
}

criterion_group!(benches, bench_lu_decomposition);
criterion_main!(benches);
