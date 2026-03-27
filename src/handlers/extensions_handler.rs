use gloo::console;
use wasm_bindgen::JsValue;

use crate::models::models::{ExtensionInput, ExtensionInputPayload};

// Function to add a new extension to the server
pub async fn add_extension(extension_input_payload: &ExtensionInputPayload) -> Result<ExtensionInput, JsValue> {
    let client = reqwest::Client::new();

    let response = client
        .post("http://localhost:3000/extensions")
        .json(extension_input_payload)
        .send()
        .await
        .map_err(|e| JsValue::from_str(&format!("Failed to add extension: {}", e)))?;
    if response.status().is_success() {
        let added_extension: ExtensionInput = response
            .json()
            .await
            .map_err(|e| JsValue::from_str(&format!("Failed to parse JSON: {}", e)))?;
        console::log!(format!("Successfully added ExtensionInput: {:?}", added_extension));
        Ok(added_extension)
    } else {
        console::log!(format!("Failed to add ExtensionInput"));
        Err(JsValue::from_str("Failed to add ExtensionInput"))
    }
}

// Function to fetch extensions from the server
pub async fn fetch_extensions() -> Result<Vec<ExtensionInput>, JsValue> {
    let client = reqwest::Client::new();
    let response = client
        .get("http://localhost:3000/extensions/list")
        .send()
        .await
        .map_err(|e| JsValue::from_str(&format!("Failed to fetch extensions: {}", e)))?;

    if response.status().is_success() {
        let extensions: Vec<ExtensionInput> = response
            .json()
            .await
            .map_err(|e| JsValue::from_str(&format!("Failed to parse JSON: {}", e)))?;
        Ok(extensions)
    } else {
        Err(JsValue::from_str("Failed to fetch extensions"))
    }
}

// Function to update a extension by ID on the server
pub async fn update_extension(extension_input: &ExtensionInput) -> Result<(), JsValue> {
    let id = &extension_input.id;
    let client = reqwest::Client::new();
    let response = client
        .put(format!("http://localhost:3000/extensions/update/{}", id))
        .json(extension_input)
        .send()
        .await
        .map_err(|e| JsValue::from_str(&format!("Failed to update extension: {:?}", e)))?;
    if response.status().is_success() {
        console::log!(format!("Successfully updated ExtensionInput with ID: {}", id));
        Ok(())
    } else {
        console::log!(format!("Failed to update ExtensionInput with ID: {}", id));
        Err(JsValue::from_str(&format!(
            "Failed to update ExtensionInput with ID: {}",
            id
        )))
    }
}

// Function to delete a extension by ID from the server
pub async fn delete_extension(id: &str) -> Result<(), JsValue> {
    let client = reqwest::Client::new();
    let response = client
        .delete(format!("http://localhost:3000/extensions/delete/{}", id))
        .send()
        .await
        .map_err(|e| JsValue::from_str(&format!("Failed to delete extension: {}", e)))?;
    if response.status().is_success() {
        console::log!(format!("Successfully deleted ExtensionInput with ID: {}", id));
        Ok(())
    } else {
        console::log!(format!("Failed to delete ExtensionInput with ID: {}", id));
        Err(JsValue::from_str(&format!(
            "Failed to delete ExtensionInput with ID: {}",
            id
        )))
    }
}
