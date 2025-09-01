use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
pub struct Input {
    pub command: String,
    pub payload: Value
}

#[derive(Deserialize)]
pub struct GetCommand {
    pub key: String
}

#[derive(Deserialize)]

pub struct SetCommand {
    pub key: String,
    pub value: String
}

#[derive(Deserialize)]
pub struct DeleteCommand {
    pub key: String
}