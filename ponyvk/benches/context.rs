use criterion::{black_box, criterion_group, criterion_main, Criterion};
use ponyvk_core::context::Context;
use ponyvk_utils::di::DependencyMap;

fn check_context(ctx: Context) {
    assert_eq!(ctx.event().as_str().unwrap(), "like event");
}

fn benchmark_clone_context(c: &mut Criterion) {
    let di = DependencyMap::new();
    let raw_event = ponyvk::updates::Update::from("like event");
    let api_ctx = ponyvk::api::prelude::API::from("like token").create_context();
    let ctx = Context::new(raw_event, api_ctx, di);
    c.bench_function("clone context", |b| {
        b.iter(|| check_context(black_box(ctx.clone())))
    });
}

criterion_group!(benches, benchmark_clone_context);
criterion_main!(benches);
