use criterion::{black_box, criterion_group, criterion_main, Criterion};
use ponyvk_dispatch::context::Context;
use ponyvk_updates::longpoll::responses::{LongPollObject, LongPollType, LongPollUpdate};

fn check_context(ctx: &Context) {
    let _ = ctx.clone();
}

fn benchmark_clone_context(c: &mut Criterion) {
    let raw_event = LongPollUpdate {
        update_type: LongPollType::MessageNew,
        object: LongPollObject::from("like event"),
        group_id: 0,
        secret: None,
        update_id: String::new(),
    };
    let api_ctx = ponyvk::api::prelude::API::from("like token").create_context();
    let ctx = Context::new(raw_event, api_ctx);
    c.bench_function("clone context", |b| {
        b.iter(|| check_context(black_box(&ctx)))
    });
}

criterion_group!(benches, benchmark_clone_context);
criterion_main!(benches);
