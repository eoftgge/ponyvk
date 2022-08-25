use serde::Serialize;

#[derive(Serialize)]
pub struct GroupsGetLongPollServerParams {
    pub group_id: u64,
}
