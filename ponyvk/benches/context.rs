use criterion::{black_box, criterion_group, criterion_main, Criterion};
use ponyvk_dispatch::context::Context;

fn check_context(ctx: &Context) {
    let _ = ctx.clone();
}

fn benchmark_clone_context(c: &mut Criterion) {
    let raw_event = ponyvk::updates::Update::from("like event");
    let api_ctx = ponyvk::api::prelude::API::from("like token").create_context();
    let ctx = Context::new(raw_event, api_ctx);
    c.bench_function("clone context", |b| {
        b.iter(|| check_context(black_box(&ctx)))
    });
}

criterion_group!(benches, benchmark_clone_context);
criterion_main!(benches);
