use gloo::console;
use wasm_bindgen::JsValue;

use crate::models::models::{RangeInput, RangeInputPayload};

// Function to update a range by ID on the server
pub async fn update_range(range_input: &RangeInput) -> Result<(), JsValue> {
    let id = &range_input.id;
    let client = reqwest::Client::new();
    let response = client
        .put(format!("http://localhost:3000/ranges/update/{}", id))
        .json(range_input)
        .send()
        .await
        .map_err(|e| JsValue::from_str(&format!("Failed to update range: {:?}", e)))?;
    if response.status().is_success() {
        console::log!(format!("Successfully updated RangeInput with ID: {}", id));
        Ok(())
    } else {
        console::log!(format!("Failed to update RangeInput with ID: {}", id));
        Err(JsValue::from_str(&format!(
            "Failed to update RangeInput with ID: {}",
            id
        )))
    }
}

// Function to delete a range by ID from the server
pub async fn delete_range(id: &str) -> Result<(), JsValue> {
    let client = reqwest::Client::new();
    let response = client
        .delete(format!("http://localhost:3000/ranges/delete/{}", id))
        .send()
        .await
        .map_err(|e| JsValue::from_str(&format!("Failed to delete range: {}", e)))?;
    if response.status().is_success() {
        console::log!(format!("Successfully deleted RangeInput with ID: {}", id));
        Ok(())
    } else {
        console::log!(format!("Failed to delete RangeInput with ID: {}", id));
        Err(JsValue::from_str(&format!(
            "Failed to delete RangeInput with ID: {}",
            id
        )))
    }
}

// Function to add a new range to the server
pub async fn add_range(range_input_payload: &RangeInputPayload) -> Result<RangeInput, JsValue> {
    let client = reqwest::Client::new();

    let response = client
        .post("http://localhost:3000/ranges")
        .json(range_input_payload)
        .send()
        .await
        .map_err(|e| JsValue::from_str(&format!("Failed to add range: {}", e)))?;
    if response.status().is_success() {
        let added_range: RangeInput = response
            .json()
            .await
            .map_err(|e| JsValue::from_str(&format!("Failed to parse JSON: {}", e)))?;
        console::log!(format!("Successfully added RangeInput: {:?}", added_range));
        Ok(added_range)
    } else {
        console::log!(format!("Failed to add RangeInput"));
        Err(JsValue::from_str("Failed to add RangeInput"))
    }
}

// Function to fetch ranges from the server
pub async fn fetch_ranges() -> Result<Vec<RangeInput>, JsValue> {
    let client = reqwest::Client::new();
    let response = client
        .get("http://localhost:3000/ranges/list")
        .send()
        .await
        .map_err(|e| JsValue::from_str(&format!("Failed to fetch ranges: {}", e)))?;

    if response.status().is_success() {
        let ranges: Vec<RangeInput> = response
            .json()
            .await
            .map_err(|e| JsValue::from_str(&format!("Failed to parse JSON: {}", e)))?;
        Ok(ranges)
    } else {
        Err(JsValue::from_str("Failed to fetch ranges"))
    }
}
