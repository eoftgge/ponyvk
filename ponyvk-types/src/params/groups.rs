use serde::Serialize;

#[derive(Serialize)]
pub struct GetLongPollServerParams {
    pub group_id: u64,
}
