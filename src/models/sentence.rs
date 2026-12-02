use serde::{Deserialize, Serialize};


#[derive(Debug, Deserialize, Serialize)]
pub struct Sentence {
    pub id: String,
    pub sentence : String
}
