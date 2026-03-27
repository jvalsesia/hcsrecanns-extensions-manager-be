use std::collections::HashMap;

use gloo::console;
use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;
use yew::{
    Callback, Event, Html, function_component, html, platform::spawn_local, use_effect_with, use_state, use_state_eq,
};

use crate::{
    handlers::ranges_handler::{add_range, delete_range, fetch_ranges, update_range},
    models::models::{EditRangeState, RangeInput, RangeInputPayload, RangesProps},
};

#[function_component(RangesPage)]
pub fn operations_page(_props: &RangesProps) -> Html {
    let ranges = use_state(Vec::<RangeInput>::new);
    let editing_states = use_state(HashMap::<String, EditRangeState>::new);
    let new_min = use_state(|| 0i32);
    let new_max = use_state(|| 10i32);
    let loading = use_state(|| false);
    let error = use_state(|| None::<String>);

    let show_modal = use_state_eq(|| false);
    let range_to_delete = use_state_eq(|| None::<RangeInput>);

    // Fetch ranges on component mount
    {
        let ranges = ranges.clone();
        let loading = loading.clone();
        let error = error.clone();

        use_effect_with((), move |_| {
            spawn_local(async move {
                loading.set(true);
                error.set(None);

                match fetch_ranges().await {
                    Ok(fetched_ranges) => {
                        ranges.set(fetched_ranges);
                        console::log!(&format!("Fetched ranges: {:?}", *ranges));
                    }
                    Err(e) => {
                        error.set(Some(format!("Failed to fetch ranges: {:?}", e)));
                        console::error!(&format!("Error fetching ranges: {:?}", e));
                    }
                }

                loading.set(false);
            });
        });
    }

    // Add new range
    let on_add_range = {
        let ranges = ranges.clone();
        let new_min = new_min.clone();
        let new_max = new_max.clone();
        let loading = loading.clone();
        let error = error.clone();

        Callback::from(move |_| {
            let ranges = ranges.clone();
            let new_min = new_min.clone();
            let new_max = new_max.clone();
            let loading = loading.clone();
            let error = error.clone();

            // if min is equal or greater than max, show error
            if *new_min >= *new_max {
                error.set(Some("Min value must be less than Max value".to_string()));
                return;
            }

            spawn_local(async move {
                loading.set(true);
                error.set(None);

                let new_range_payload = RangeInputPayload {
                    min: *new_min,
                    max: *new_max,
                };

                console::log!(&format!("Ranges before addition: {:?}", *ranges));
                console::log!(&format!("Adding new range: {:?}", new_range_payload));

                match add_range(&new_range_payload).await {
                    Ok(new_added_range) => {
                        console::log!(&format!("Successfully added range: {:?}", new_added_range));
                        let mut current_ranges = (*ranges).clone();
                        current_ranges.push(new_added_range);
                        ranges.set(current_ranges);
                        new_min.set(0);
                        new_max.set(10);
                        console::log!(&format!("Ranges after addition: {:?}", *ranges));
                    }
                    Err(e) => {
                        error.set(Some(format!("Failed to add range: {:?}", e)));
                    }
                }

                loading.set(false);
            });
        })
    };

    // When user clicks delete, open modal
    let on_request_delete = {
        let show_modal = show_modal.clone();
        let range_to_delete = range_to_delete.clone();
        Callback::from(move |range: RangeInput| {
            range_to_delete.set(Some(range));
            show_modal.set(true);
        })
    };

    // Delete range
    let on_delete_range = {
        let ranges = ranges.clone();
        let loading = loading.clone();
        let error = error.clone();
        let show_modal = show_modal.clone();

        Callback::from(move |id: String| {
            let ranges = ranges.clone();
            let loading = loading.clone();
            let error = error.clone();
            let show_modal = show_modal.clone();
            spawn_local(async move {
                loading.set(true);
                error.set(None);

                match delete_range(&id).await {
                    Ok(_) => {
                        let current_ranges = (*ranges).clone();
                        let updated_ranges: Vec<RangeInput> =
                            current_ranges.into_iter().filter(|r| r.id != id).collect();
                        ranges.set(updated_ranges);
                    }
                    Err(e) => {
                        error.set(Some(format!("Failed to delete range: {:?}", e)));
                    }
                }

                loading.set(false);
                show_modal.set(false);
            });
        })
    };

    // Update range
    let on_update_range = {
        let ranges = ranges.clone();
        let editing_states = editing_states.clone();
        let loading = loading.clone();
        let error = error.clone();

        Callback::from(move |id: String| {
            let ranges = ranges.clone();
            let editing_states = editing_states.clone();
            let loading = loading.clone();
            let error = error.clone();

            spawn_local(async move {
                if let Some(edit_state) = editing_states.get(&id) {
                    loading.set(true);
                    error.set(None);

                    // if min is equal or greater than max, show error
                    if edit_state.min >= edit_state.max {
                        loading.set(false);
                        error.set(Some("Min value must be less than Max value".to_string()));
                        return;
                    }
                    let updated_range = RangeInput {
                        id: id.clone(),
                        min: edit_state.min,
                        max: edit_state.max,
                    };

                    match update_range(&updated_range).await {
                        Ok(_) => {
                            let current_ranges = (*ranges).clone();
                            let updated_ranges: Vec<RangeInput> = current_ranges
                                .into_iter()
                                .map(|r| if r.id == id { updated_range.clone() } else { r })
                                .collect();
                            ranges.set(updated_ranges);

                            let mut current_editing = (*editing_states).clone();
                            current_editing.remove(&id);
                            editing_states.set(current_editing);
                        }
                        Err(e) => {
                            error.set(Some(format!("Failed to update range: {:?}", e)));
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

        Callback::from(move |range: RangeInput| {
            let mut current_editing = (*editing_states).clone();
            current_editing.insert(
                range.id.clone(),
                EditRangeState {
                    min: range.min,
                    max: range.max,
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
                    "min" => edit_state.min = value,
                    "max" => edit_state.max = value,
                    _ => {}
                }
            }
            editing_states.set(current_editing);
        })
    };

    html! {



        <div class="ranges-page">
            <h1>{"Ranges"}</h1>

            if let Some(error_msg) = (*error).as_ref() {
                <div class="error">
                    {error_msg}
                </div>
            }

         <div class="container">
            // Add new range form
            <div class="add-form">
                <h2>{"Add New Range"}</h2>
                <div class="form-group">
                    <label>{"Min: "}</label>
                    <input
                        type="number"
                        value={new_min.to_string()}
                        onchange={
                            let new_min = new_min.clone();
                            Callback::from(move |e: Event| {
                                let target = e.target().unwrap();
                                let input = target.dyn_into::<HtmlInputElement>().unwrap();
                                new_min.set(input.value().parse().unwrap_or(0));
                            })
                        }
                    />
                </div>
                <div class="form-group">
                    <label>{"Max: "}</label>
                    <input
                        type="number"
                        value={new_max.to_string()}
                        onchange={
                            let new_max = new_max.clone();
                            Callback::from(move |e: Event| {
                                let target = e.target().unwrap();
                                let input = target.dyn_into::<HtmlInputElement>().unwrap();
                                new_max.set(input.value().parse().unwrap_or(10));
                            })
                        }
                    />
                </div>
                <button onclick={on_add_range} disabled={*loading}>
                    {"Add Range"}
                </button>
            </div>
         </div>
            // Ranges table
            <div class="table-container">
                <table>
                    <thead>
                        <tr>
                            <th>{"Min"}</th>
                            <th>{"Max"}</th>
                            <th>{"Actions"}</th>
                        </tr>
                    </thead>
                    <tbody>
                        {
                            ranges.iter().map(|range| {
                                let is_editing = editing_states.contains_key(&range.id);
                                let edit_state = editing_states.get(&range.id);

                                html! {
                                    <tr key={range.id.clone()}>
                                        <td>
                                            if is_editing {
                                                <input
                                                    type="number"
                                                    value={edit_state.unwrap().min.to_string()}
                                                    onchange={
                                                        let id = range.id.clone();
                                                        let on_edit_change = on_edit_change.clone();
                                                        Callback::from(move |e: Event| {
                                                            let target = e.target().unwrap();
                                                            let input = target.dyn_into::<HtmlInputElement>().unwrap();
                                                            let value = input.value().parse().unwrap_or(0);
                                                            on_edit_change.emit((id.clone(), "min".to_string(), value));
                                                        })
                                                    }
                                                />
                                            } else {
                                                {range.min}
                                            }
                                        </td>
                                        <td>
                                            if is_editing {
                                                <input
                                                    type="number"
                                                    value={edit_state.unwrap().max.to_string()}
                                                    onchange={
                                                        let id = range.id.clone();
                                                        let on_edit_change = on_edit_change.clone();
                                                        Callback::from(move |e: Event| {
                                                            let target = e.target().unwrap();
                                                            let input = target.dyn_into::<HtmlInputElement>().unwrap();
                                                            let value = input.value().parse().unwrap_or(0);
                                                            on_edit_change.emit((id.clone(), "max".to_string(), value));
                                                        })
                                                    }
                                                />
                                            } else {
                                                {range.max}
                                            }
                                        </td>
                                        <td class="actions">
                                            if is_editing {
                                                <button
                                                    onclick={
                                                        let id = range.id.clone();
                                                        let on_update_range = on_update_range.clone();
                                                        Callback::from(move |_| {
                                                            on_update_range.emit(id.clone());
                                                        })
                                                    }
                                                    disabled={*loading}
                                                    class="save-btn"
                                                >
                                                    {"Save"}
                                                </button>
                                                <button
                                                    onclick={
                                                        let id = range.id.clone();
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
                                                        let range = range.clone();
                                                        let on_start_edit = on_start_edit.clone();
                                                        Callback::from(move |_| {
                                                            on_start_edit.emit(range.clone());
                                                        })
                                                    }
                                                    disabled={*loading}
                                                >
                                                    {"Edit"}
                                                </button>

                                                <button
                                                    onclick={
                                                        let range = range.clone();
                                                        let on_request_delete = on_request_delete.clone();
                                                        Callback::from(move |_| {
                                                            on_request_delete.emit(range.clone());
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
                        <p>{"Are you sure you want to delete this range?"}</p>
                        if let Some(range) = (*range_to_delete).as_ref() {
                            <p>{format!("Range: {} - {}", range.min, range.max)}</p>
                        }
                        <button  class="delete-btn"  onclick={on_delete_range.reform(move |_| range_to_delete.as_ref().unwrap().id.clone())}>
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
