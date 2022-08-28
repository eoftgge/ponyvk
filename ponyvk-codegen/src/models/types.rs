use serde::Deserialize;

#[derive(Deserialize, Debug, Eq, PartialEq, Clone)]
#[serde(rename_all = "lowercase")]
pub enum VKType {
    Integer,
    Object,
    Enum,
    Array,
    String,
    Boolean,
    Number,
}
