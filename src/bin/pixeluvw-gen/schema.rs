use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct OpenApiDocs {
    pub definitions: HashMap<String, Definition>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct Definition {
    #[serde(rename = "type")]
    pub type_: String,
    pub properties: Option<HashMap<String, Property>>,
    pub required: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct Property {
    #[serde(rename = "type")]
    pub type_: Option<String>,
    pub format: Option<String>,
    #[serde(default)]
    pub description: String,
}
