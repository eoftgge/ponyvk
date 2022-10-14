use criterion::{black_box, criterion_group, criterion_main, Criterion};

struct Test {
    x: i64,
    y: i64,
    ctx: ponyvk::api::context::APIRequestContext,
}

fn clone_di(di: &ponyvk::utils::di::DependencyMap) {
    let d = di.clone();
    let t = d.get::<Test>();
    assert_eq!(t.x, 1);
}

fn benchmark_clones_di(c: &mut Criterion) {
    let mut di = ponyvk::utils::di::DependencyMap::new();
    di.insert(String::from("123"));
    di.insert(1u8);
    di.insert(2u16);
    di.insert(3u32);
    di.insert(4u64);
    di.insert(1i64);
    di.insert(Test {
        x: 1,
        y: 3,
        ctx: ponyvk::api::prelude::API::from("like token").create_context(),
    });
    c.bench_function("clone di", |b| b.iter(|| clone_di(black_box(&di))));
}

criterion_group!(benches, benchmark_clones_di);
criterion_main!(benches);
