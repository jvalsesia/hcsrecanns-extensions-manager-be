use std::collections::HashMap;

use gloo::console;
use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;
use yew::{
    Callback, Event, Html, function_component, html, platform::spawn_local, use_effect_with, use_state, use_state_eq,
};

use crate::{
    handlers::extensions_handler::{add_extension, delete_extension, fetch_extensions, update_extension},
    models::models::{EditExtensionState, ExtensionInput, ExtensionInputPayload, ExtensionsProps},
};

#[function_component(ExtensionsPage)]
pub fn extensions_page(_props: &ExtensionsProps) -> Html {
    let extensions = use_state(Vec::<ExtensionInput>::new); // Placeholder for extensions data
    let editing_states = use_state(HashMap::<String, EditExtensionState>::new); // Placeholder for editing states
    let new_extension = use_state(|| 0i32);
    let loading = use_state(|| false);
    let error = use_state(|| None::<String>);

    let show_modal = use_state_eq(|| false);
    let extension_to_delete = use_state_eq(|| None::<ExtensionInput>);

    // Fetch extensions on component mount
    {
        let extensions = extensions.clone();
        let loading = loading.clone();
        let error = error.clone();

        use_effect_with((), move |_| {
            spawn_local(async move {
                loading.set(true);
                error.set(None);

                match fetch_extensions().await {
                    Ok(fetched_extensions) => {
                        extensions.set(fetched_extensions);
                        console::log!(&format!("Fetched extensions: {:?}", *extensions));
                    }
                    Err(e) => {
                        error.set(Some(format!("Failed to fetch extensions: {:?}", e)));
                        console::error!(&format!("Error fetching extensions: {:?}", e));
                    }
                }

                loading.set(false);
            });
        });
    }

    // Add new extension
    let on_add_extension = {
        let extensions = extensions.clone();
        let new_extension = new_extension.clone();
        let loading = loading.clone();
        let error = error.clone();

        Callback::from(move |_| {
            let extensions = extensions.clone();
            let new_extension = new_extension.clone();
            let loading = loading.clone();
            let error = error.clone();

            spawn_local(async move {
                loading.set(true);
                error.set(None);

                let new_extension_payload = ExtensionInputPayload {
                    extension: *new_extension,
                };

                console::log!(&format!("Extensions before addition: {:?}", *extensions));
                console::log!(&format!("Adding new extension: {:?}", new_extension_payload));

                match add_extension(&new_extension_payload).await {
                    Ok(new_added_extension) => {
                        console::log!(&format!("Successfully added extension: {:?}", new_added_extension));
                        let mut current_extensions = (*extensions).clone();
                        current_extensions.push(new_added_extension);
                        extensions.set(current_extensions);
                        new_extension.set(0);
                        console::log!(&format!("Extensions after addition: {:?}", *extensions));
                    }
                    Err(e) => {
                        error.set(Some(format!("Failed to add extension: {:?}", e)));
                    }
                }

                loading.set(false);
            });
        })
    };

    // When user clicks delete, open modal
    let on_request_delete = {
        let show_modal = show_modal.clone();
        let extension_to_delete = extension_to_delete.clone();
        Callback::from(move |extension: ExtensionInput| {
            extension_to_delete.set(Some(extension));
            show_modal.set(true);
        })
    };

    // Delete extension
    let on_delete_extension = {
        let extensions = extensions.clone();
        let loading = loading.clone();
        let error = error.clone();
        let show_modal = show_modal.clone();

        Callback::from(move |id: String| {
            let extensions = extensions.clone();
            let loading = loading.clone();
            let error = error.clone();
            let show_modal = show_modal.clone();

            spawn_local(async move {
                loading.set(true);
                error.set(None);

                match delete_extension(&id).await {
                    Ok(_) => {
                        let current_extensions = (*extensions).clone();
                        let updated_extensions: Vec<ExtensionInput> =
                            current_extensions.into_iter().filter(|r| r.id != id).collect();
                        extensions.set(updated_extensions);
                    }
                    Err(e) => {
                        error.set(Some(format!("Failed to delete extension: {:?}", e)));
                    }
                }

                loading.set(false);
                show_modal.set(false);
            });
        })
    };

    // Update extension
    let on_update_extension = {
        let extensions = extensions.clone();
        let editing_states = editing_states.clone();
        let loading = loading.clone();
        let error = error.clone();

        Callback::from(move |id: String| {
            let extensions = extensions.clone();
            let editing_states = editing_states.clone();
            let loading = loading.clone();
            let error = error.clone();

            spawn_local(async move {
                if let Some(edit_state) = editing_states.get(&id) {
                    loading.set(true);
                    error.set(None);

                    let updated_extension = ExtensionInput {
                        id: id.clone(),
                        extension: edit_state.extension,
                    };

                    match update_extension(&updated_extension).await {
                        Ok(_) => {
                            let current_extensions = (*extensions).clone();
                            let updated_extensions: Vec<ExtensionInput> = current_extensions
                                .into_iter()
                                .map(|r| if r.id == id { updated_extension.clone() } else { r })
                                .collect();
                            extensions.set(updated_extensions);

                            let mut current_editing = (*editing_states).clone();
                            current_editing.remove(&id);
                            editing_states.set(current_editing);
                        }
                        Err(e) => {
                            error.set(Some(format!("Failed to update extension: {:?}", e)));
                        }
                    }

                    loading.set(false);
                }
            });
        })
    };

    // Start editing
    let on_start_edit = {
        let editing_states = editing_states.clone();

        Callback::from(move |extension: ExtensionInput| {
            let mut current_editing = (*editing_states).clone();
            current_editing.insert(
                extension.id.clone(),
                EditExtensionState {
                    extension: extension.extension,
                },
            );
            editing_states.set(current_editing);
        })
    };

    // Cancel editing
    let on_cancel_edit = {
        let editing_states = editing_states.clone();

        Callback::from(move |id: String| {
            let mut current_editing = (*editing_states).clone();
            current_editing.remove(&id);
            editing_states.set(current_editing);
        })
    };

    // Update editing state
    let on_edit_change = {
        let editing_states = editing_states.clone();

        Callback::from(move |(id, field, value): (String, String, i32)| {
            let mut current_editing = (*editing_states).clone();
            if let Some(edit_state) = current_editing.get_mut(&id) {
                match field.as_str() {
                    "extension" => edit_state.extension = value,
                    _ => {}
                }
            }
            editing_states.set(current_editing);
        })
    };

    html! {
        <div class="extensions-page">
            <h1>{"Extensions"}</h1>

            if let Some(error_msg) = (*error).as_ref() {
                <div class="error">
                    {error_msg}
                </div>
            }

            <div class="container">
            // Add new extension form
            <div class="add-form">
                <h2>{"Add New Extension"}</h2>
                <div class="form-group">
                    <label>{"Extension: "}</label>
                    <input
                        type="number"
                        value={new_extension.to_string()}
                        onchange={
                            let new_extension = new_extension.clone();
                            Callback::from(move |e: Event| {
                                let target = e.target().unwrap();
                                let input = target.dyn_into::<HtmlInputElement>().unwrap();
                                new_extension.set(input.value().parse().unwrap_or(0));
                            })
                        }
                    />
                </div>

                <button onclick={on_add_extension} disabled={*loading}>
                    {"Add Extension"}
                </button>
            </div>
         </div>

           <div class="table-container">
                <table>
                    <thead>
                        <tr>
                            <th>{"Extension"}</th>
                            <th>{"Actions"}</th>
                        </tr>
                    </thead>
                    <tbody>
                        {
                            extensions.iter().map(|extension| {
                                let is_editing = editing_states.contains_key(&extension.id);
                                let edit_state = editing_states.get(&extension.id);

                                html! {
                                    <tr key={extension.id.clone()}>
                                        <td>
                                            if is_editing {
                                                <input
                                                    type="number"
                                                    value={edit_state.unwrap().extension.to_string()}
                                                    onchange={
                                                        let id = extension.id.clone();
                                                        let on_edit_change = on_edit_change.clone();
                                                        Callback::from(move |e: Event| {
                                                            let target = e.target().unwrap();
                                                            let input = target.dyn_into::<HtmlInputElement>().unwrap();
                                                            let value = input.value().parse().unwrap_or(0);
                                                            on_edit_change.emit((id.clone(), "extension".to_string(), value));
                                                        })
                                                    }
                                                />
                                            } else {
                                                {extension.extension}
                                            }
                                        </td>

                                        <td class="actions">
                                            if is_editing {
                                                <button
                                                    onclick={
                                                        let id = extension.id.clone();
                                                        let on_update_extension = on_update_extension.clone();
                                                        Callback::from(move |_| {
                                                            on_update_extension.emit(id.clone());
                                                        })
                                                    }
                                                    disabled={*loading}
                                                    class="save-btn"
                                                >
                                                    {"Save"}
                                                </button>
                                                <button
                                                    onclick={
                                                        let id = extension.id.clone();
                                                        let on_cancel_edit = on_cancel_edit.clone();
                                                        Callback::from(move |_| {
                                                            on_cancel_edit.emit(id.clone());
                                                        })
                                                    }
                                                    disabled={*loading}
                                                    class="cancel-btn"
                                                >
                                                    {"Cancel"}
                                                </button>
                                            } else {
                                                <button
                                                    onclick={
                                                        let extension = extension.clone();
                                                        let on_start_edit = on_start_edit.clone();
                                                        Callback::from(move |_| {
                                                            on_start_edit.emit(extension.clone());
                                                        })
                                                    }
                                                    disabled={*loading}
                                                >
                                                    {"Edit"}
                                                </button>

                                                <button
                                                    onclick={
                                                        let extension = extension.clone();
                                                        let on_request_delete = on_request_delete.clone();
                                                        Callback::from(move |_| {
                                                            on_request_delete.emit(extension.clone());
                                                        })
                                                    }
                                                    disabled={*loading}
                                                    class="delete-btn"
                                                >
                                                    {"Delete"}
                                                </button>

                                            }
                                        </td>
                                    </tr>
                                }
                            }).collect::<Html>()
                        }
                    </tbody>
                </table>


            </div>


            if *loading {
                <div class="loading">{"Loading..."}</div>
            }

             if *show_modal {
                <div class="modal-backdrop">
                <div class="modal">
                    <div class="modal-content">
                        <h2>{"Confirm Deletion"}</h2>
                        <p>{"Are you sure you want to delete this extension?"}</p>
                        if let Some(extension) = (*extension_to_delete).as_ref() {
                            <p>{format!("Extension: {}", extension.extension)}</p>
                        }
                        <button  class="delete-btn"  onclick={on_delete_extension.reform(move |_| extension_to_delete.as_ref().unwrap().id.clone())}>
                            {"Delete"}
                        </button>
                        <button  class="cancel-btn" onclick={Callback::from(move |_| show_modal.set(false))}>
                            {"Cancel"}
                        </button>
                    </div>
                </div>
                 </div>
            }

        </div>
    }
}
