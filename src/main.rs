use std::rc::Rc;

use common::html::inject_neo_css;
use common::i18n::Translator;
use common::i18n::initialize_translations;
use common::resources::WebResources;
use common::wasm_logger;
use log::{debug, info, warn};

use template_ui::login::state::LoginState;

use crate::app_state::AppState;
use crate::routes::Main;
use bounce::BounceRoot;
use web_sys::window;
use yew::function_component;
use yew::prelude::*;
use yew_hooks::use_mount;
use yew_router::HashRouter;

pub mod app_state;
pub mod components;
pub mod handlers;
pub mod models;
pub mod routes;

#[function_component]
fn App() -> Html {
    use_mount(|| {
        if inject_neo_css().is_ok() {
            debug!("Neo CSS loaded!");
        }
    });

    let location = window().expect("No window found").location();
    let href = location.href().unwrap_or_default();
    info!("href: {:?}", href);

    let resources: WebResources = match href.contains("8090") {
        true => WebResources::with_base_path("http://localhost:8090"),
        false => WebResources::try_from(href).expect("Could not parse URL"),
    };
    debug!(
        "REST API location: {}; in debug-mode {}",
        resources.base_path(),
        resources.is_local()
    );
    let resources = Rc::from(resources);

    // use real translator in production code
    let translator = use_reducer(Translator::default);
    if let Err(err) = initialize_translations(&translator.clone(), None) {
        warn!("Failed to initialize translations: {err}");
    }

    let login_state = use_reducer(LoginState::default);
    let app_state = AppState::new(resources, login_state, translator.clone());

    debug!("app_state: {:?}", app_state);

    html! {
        <BounceRoot>
            <ContextProvider<Translator> context={(*translator).clone()} >
                <ContextProvider<AppState> context={app_state} >
                    <HashRouter>
                        <Main />
                    </HashRouter>
                </ContextProvider<AppState>>
            </ContextProvider<Translator>>
        </BounceRoot>
    }
}

fn main() {
    wasm_logger::init(wasm_logger::Config::default());
    //store_version();

    // find root_element with id="app"
    let document = gloo::utils::document();
    let body = document.query_selector("body").unwrap().unwrap();
    let root_element = document.create_element("div").unwrap();
    body.append_child(&root_element).unwrap();
    yew::Renderer::<App>::with_root(root_element).render();
}
