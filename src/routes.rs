use crate::app_state::AppState;
use crate::components::extensions::ExtensionsPage;
use crate::components::ranges::RangesPage;

use common::i18n::t;
use common::{
    i18n::{Translator, ft},
    log, yew_router,
};
use common_rust_web::components;
use components::neo::leftnavigation::{NavigationItem, NavigationItems};
use log::{debug, info};
use template_ui::{avaya_frame::AvayaFrame, login::form::LoginForm, user::manager::UserDetailsProvider};
use yew::prelude::*;
use yew_router::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Routable, Debug)]
pub enum Route {
    #[at("/")]
    Extensions,
    #[at("/ranges")]
    Ranges,
    #[not_found]
    #[at("/404")]
    NotFound,
}

static mut TRANSLATOR: Option<Translator> = None;
pub fn lt(key: &str) -> String {
    let translate_string;
    #[allow(static_mut_refs)]
    unsafe {
        translate_string = t(key, &TRANSLATOR).to_owned().to_string()
    }
    translate_string
}

#[function_component(Main)]
pub fn main_component() -> Html {
    info!("Rendering main component");
    unsafe {
        TRANSLATOR = use_context::<Translator>();
    }
    let menu_items = html_nested! (
        <NavigationItems<Route>>
            <NavigationItem<Route> route={Route::Extensions} title="Extensions" />
            <NavigationItem<Route> route={Route::Ranges} title="Ranges" />
        </NavigationItems<Route>>
    );

    let state = use_context::<AppState>().expect("No app state found");
    let login_state = state.get_login_state();
    let user_details_state = state.get_user_details_state();
    let temp_tr = &use_context::<Translator>();
    let title = ft(temp_tr, "Extensions Manager", None);
    //let subtitle = ft(temp_tr, "Manager", None);
    let login_provider = user_details_state.login_provider();
    let route = use_route().unwrap_or(Route::Extensions);

    debug!("is_logged_in: {}, routing to: {:?}", login_state.is_logged_in(), route);
    let web_resources = state.get_web_resources();

    if login_state.is_logged_in() {
        html! (
            <AvayaFrame<Route> {title}  {menu_items} {user_details_state} translator={state.get_translator()} web_resources={web_resources}>
                <Switch<Route> render={switch} />
            </AvayaFrame<Route>>
        )
    } else {
        html! (
            <AvayaFrame<Route> {title} {user_details_state} translator={state.get_translator()} {web_resources}>
                <LoginForm {login_provider}  />
            </AvayaFrame<Route>>
        )
    }
}

#[allow(unused_braces)]
fn switch(route: Route) -> Html {
    debug!("Rendering route: {:?}", route);

    match route {
        Route::NotFound => {
            html! ( <div><h1>{"404"}</h1><br/><h3>{"not_found"}</h3></div> )
        }
        Route::Ranges => {
            html! ( <RangesPage /> )
        }
        Route::Extensions => {
            html! ( <ExtensionsPage /> )
        }
    }
}
