use common::{i18n::Translator, resources::WebResources};
use log::info;
use reqwest::header::{HeaderMap, HeaderValue};
use std::rc::Rc;
use template_ui::login::provider::UserManagerBackend;
use template_ui::{login::state::LoginState, user::manager::UserManager};
use yew::UseReducerHandle;

#[derive(Clone, Debug, PartialEq)]
pub struct AppState {
    login_state: UseReducerHandle<LoginState>,
    user_details_state: Rc<UserManager>,
    resources: Rc<WebResources>,
    translator: UseReducerHandle<Translator>,
}

impl AppState {
    pub fn new(
        resources: Rc<WebResources>,
        login_state: UseReducerHandle<LoginState>,
        translator: UseReducerHandle<Translator>,
    ) -> Self {
        let login_provider = initialize_login_provider(resources.clone(), login_state.clone());

        Self {
            login_state: login_state.clone(),
            user_details_state: Rc::from(UserManager::new(login_state, login_provider)),
            resources,
            translator,
        }
    }

    pub fn get_login_state(&self) -> UseReducerHandle<LoginState> {
        self.login_state.clone()
    }

    pub fn get_user_details_state(&self) -> Rc<UserManager> {
        self.user_details_state.clone()
    }

    pub fn get_translator(&self) -> UseReducerHandle<Translator> {
        self.translator.clone()
    }

    pub fn get_web_resources(&self) -> Rc<WebResources> {
        self.resources.clone()
    }

    pub fn get_headers(&self) -> HeaderMap {
        let token = self.get_login_state().get_token().expect("No token present");
        let mut headers: HeaderMap = HeaderMap::new();
        let header_string = format!("Bearer {}", token);
        let header_value = HeaderValue::from_str(&header_string).expect("Invalid header value");
        headers.insert("Authorization", header_value);
        headers
    }
}

#[cfg(feature = "no_auth")]
fn initialize_login_provider(
    _resources: Rc<WebResources>,
    login_state: UseReducerHandle<LoginState>,
) -> Rc<dyn UserManagerBackend> {
    use template_ui::login::provider::MockedLoginProvider;

    info!("Using mocked login provider");
    Rc::new(MockedLoginProvider::new(login_state.clone()))
}

#[cfg(not(feature = "no_auth"))]
fn initialize_login_provider(
    resources: Rc<WebResources>,
    login_state: UseReducerHandle<LoginState>,
) -> Rc<dyn UserManagerBackend> {
    use template_ui::login::provider::HcsLoginProvider;

    info!("Using HCS login provider");
    Rc::new(HcsLoginProvider::new(resources.clone(), login_state.clone()))
}
