use serde::{Deserialize, Serialize};
use yew::Properties;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RangeInput {
    pub id: String,
    pub min: i32,
    pub max: i32,
}

#[derive(Debug, Serialize)]
pub struct RangeInputPayload {
    pub min: i32,
    pub max: i32,
}

#[derive(Clone, PartialEq)]
pub struct EditRangeState {
    pub min: i32,
    pub max: i32,
}

#[derive(Properties, Clone, PartialEq)]
pub struct RangesProps {}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ExtensionInput {
    pub id: String,
    pub extension: i32,
}

#[derive(Debug, Serialize)]
pub struct ExtensionInputPayload {
    pub extension: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EditExtensionState {
    pub extension: i32,
}

#[derive(Properties, Clone, PartialEq)]
pub struct ExtensionsProps {}
