use std::cell::{Cell, RefCell};

use gloo_net::http::{Request, RequestBuilder, Response};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;
use web_sys::Storage;
use web_sys::js_sys::Date;

const API_BASE_URL: &str = "http://localhost:8080";
const PAGE_LIMIT: u32 = 100;
const TOKEN_STORAGE_KEY: &str = "blog_token";

#[derive(Deserialize, Serialize)]
struct Post {
    id: i64,
    title: String,
    content: String,
    author_id: i64,
    created_at: String,
    updated_at: String,
}

#[derive(Deserialize)]
struct PostsPage {
    posts: Vec<Post>,
    total: i64,
    offset: u32,
}

#[derive(Serialize)]
struct CreatePostRequest {
    title: String,
    content: String,
}

#[derive(Serialize)]
struct UpdatePostRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    content: Option<String>,
}

#[derive(Serialize)]
struct RegisterRequest {
    username: String,
    email: String,
    password: String,
}

#[derive(Serialize)]
struct LoginRequest {
    username: String,
    password: String,
}

#[derive(Deserialize)]
struct AuthResponse {
    token: String,
    user: User,
}

#[derive(Deserialize, Serialize)]
struct User {
    id: i64,
    username: String,
    email: String,
    created_at: String,
}

#[derive(Deserialize)]
struct TokenClaims {
    user_id: i64,
    exp: i64,
}

#[derive(Deserialize)]
struct HttpError {
    error: String,
}

#[wasm_bindgen]
pub struct BlogApp {
    api_base_url: String,
    token: RefCell<Option<String>>,
    auth_request_id: Cell<u64>,
}

#[wasm_bindgen]
impl BlogApp {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<BlogApp, JsValue> {
        Ok(Self {
            api_base_url: API_BASE_URL.to_owned(),
            token: RefCell::new(get_token_from_storage().ok().flatten()),
            auth_request_id: Cell::new(0),
        })
    }

    pub async fn register(
        &self,
        username: String,
        email: String,
        password: String,
    ) -> Result<JsValue, JsValue> {
        let request = RegisterRequest {
            username,
            email,
            password,
        };
        self.authenticate("register", &request).await
    }

    pub async fn login(&self, username: String, password: String) -> Result<JsValue, JsValue> {
        let request = LoginRequest { username, password };
        self.authenticate("login", &request).await
    }

    pub fn logout(&self) -> Result<(), JsValue> {
        token_storage()?
            .remove_item(TOKEN_STORAGE_KEY)
            .map_err(|_| JsValue::from_str("Failed to remove the session from localStorage"))?;
        self.next_auth_request_id();
        *self.token.borrow_mut() = None;
        Ok(())
    }

    pub fn is_authenticated(&self) -> Result<JsValue, JsValue> {
        Ok(JsValue::from_bool(self.current_user_id().is_some()))
    }

    pub fn current_user_id(&self) -> Option<i64> {
        let token = self.token.borrow();
        let (_, payload_and_signature) = token.as_deref()?.split_once('.')?;
        let (payload, _) = payload_and_signature.split_once('.')?;
        let base64 = payload.replace('-', "+").replace('_', "/");
        let decoded = web_sys::window()?.atob(&base64).ok()?;
        let bytes: Vec<u8> = decoded.chars().map(|character| character as u8).collect();
        let claims: TokenClaims = serde_json::from_slice(&bytes).ok()?;
        (Date::now() / 1000.0 < claims.exp as f64).then_some(claims.user_id)
    }

    pub async fn create_post(&self, title: String, content: String) -> Result<JsValue, JsValue> {
        let url = format!("{}/api/posts", self.api_base_url);
        let body = CreatePostRequest { title, content };
        self.write_post(Request::post(&url), &body).await
    }

    pub async fn update_post(
        &self,
        id: i64,
        title: Option<String>,
        content: Option<String>,
    ) -> Result<JsValue, JsValue> {
        let url = format!("{}/api/posts/{id}", self.api_base_url);
        let body = UpdatePostRequest { title, content };
        self.write_post(Request::put(&url), &body).await
    }

    pub async fn delete_post(&self, id: i64) -> Result<JsValue, JsValue> {
        let url = format!("{}/api/posts/{id}", self.api_base_url);
        let request = self.with_bearer_token(Request::delete(&url))?;
        let response = request.send().await.map_err(|error| {
            JsValue::from_str(&format!("Failed to send delete post request: {error}"))
        })?;
        let status = check_response(response).await?.status();
        if status != 204 {
            return Err(JsValue::from_str(&format!(
                "Unexpected HTTP {status} when deleting post"
            )));
        }
        Ok(JsValue::UNDEFINED)
    }

    pub async fn load_posts(&self) -> Result<JsValue, JsValue> {
        let endpoint = format!("{}/api/posts", self.api_base_url);
        let mut posts = Vec::new();
        let mut offset = 0;

        loop {
            let url = format!("{endpoint}?limit={PAGE_LIMIT}&offset={offset}");
            let response = Request::get(&url).send().await.map_err(|error| {
                JsValue::from_str(&format!("Failed to load posts at offset {offset}: {error}"))
            })?;

            let response = check_response(response).await?;
            let page: PostsPage = response.json().await.map_err(|error| {
                JsValue::from_str(&format!("Invalid posts page at offset {offset}: {error}"))
            })?;
            if page.offset != offset {
                return Err(JsValue::from_str(&format!(
                    "Expected posts at offset {offset}, received offset {}",
                    page.offset
                )));
            }

            let received = page.posts.len();
            let next_offset = i64::from(offset) + received as i64;
            posts.extend(page.posts);
            if received == 0 || next_offset >= page.total {
                break;
            }
            offset = u32::try_from(next_offset)
                .map_err(|_| JsValue::from_str("Posts offset exceeds the API limit"))?;
        }

        to_js_value(&posts)
            .map_err(|error| JsValue::from_str(&format!("Failed to serialize posts: {error}")))
    }
}

impl BlogApp {
    fn with_bearer_token(&self, request: RequestBuilder) -> Result<RequestBuilder, JsValue> {
        let token = self.token.borrow();
        let token = token
            .as_deref()
            .ok_or_else(|| JsValue::from_str("Sign in to modify posts"))?;
        if !token.bytes().all(|byte| byte.is_ascii_graphic()) {
            return Err(JsValue::from_str("Invalid session token"));
        }
        Ok(request.header("Authorization", &format!("Bearer {token}")))
    }

    async fn write_post(
        &self,
        request: RequestBuilder,
        body: &impl Serialize,
    ) -> Result<JsValue, JsValue> {
        let request = self
            .with_bearer_token(request)?
            .json(body)
            .map_err(|error| {
                JsValue::from_str(&format!("Failed to prepare post request: {error}"))
            })?;
        let response = request
            .send()
            .await
            .map_err(|error| JsValue::from_str(&format!("Failed to send post request: {error}")))?;
        let response = check_response(response).await?;
        let post: Post = response
            .json()
            .await
            .map_err(|error| JsValue::from_str(&format!("Invalid post response: {error}")))?;
        to_js_value(&post)
            .map_err(|error| JsValue::from_str(&format!("Failed to serialize post: {error}")))
    }

    async fn authenticate(&self, action: &str, body: &impl Serialize) -> Result<JsValue, JsValue> {
        let request_id = self.next_auth_request_id();
        let storage = token_storage()?;
        let url = format!("{}/api/auth/{action}", self.api_base_url);
        let request = Request::post(&url).json(body).map_err(|error| {
            JsValue::from_str(&format!("Failed to prepare {action} request: {error}"))
        })?;
        let response = request.send().await.map_err(|error| {
            JsValue::from_str(&format!("Failed to send {action} request: {error}"))
        })?;
        let response = check_response(response).await?;
        let AuthResponse { token, user } = response
            .json()
            .await
            .map_err(|error| JsValue::from_str(&format!("Invalid {action} response: {error}")))?;

        if request_id != self.auth_request_id.get() {
            return Err(JsValue::from_str("Authentication request was superseded"));
        }
        if token.is_empty() {
            return Err(JsValue::from_str(
                "Authentication response has an empty token",
            ));
        }
        let user = to_js_value(&user)
            .map_err(|error| JsValue::from_str(&format!("Failed to serialize user: {error}")))?;
        save_token_to_storage(&storage, &token)?;
        *self.token.borrow_mut() = Some(token);
        Ok(user)
    }

    fn next_auth_request_id(&self) -> u64 {
        let request_id = self.auth_request_id.get().wrapping_add(1);
        self.auth_request_id.set(request_id);
        request_id
    }
}

async fn check_response(response: Response) -> Result<Response, JsValue> {
    if response.ok() {
        return Ok(response);
    }

    let status = response.status();
    let message = match response.json::<HttpError>().await {
        Ok(body) => format!("HTTP {status}: {}", body.error),
        Err(_) => format!("HTTP {status}"),
    };
    Err(JsValue::from_str(&message))
}

fn to_js_value(value: &impl Serialize) -> Result<JsValue, serde_wasm_bindgen::Error> {
    let serializer =
        serde_wasm_bindgen::Serializer::new().serialize_large_number_types_as_bigints(true);
    value.serialize(&serializer)
}

fn token_storage() -> Result<Storage, JsValue> {
    let unavailable = || JsValue::from_str("localStorage is unavailable");
    web_sys::window()
        .ok_or_else(unavailable)?
        .local_storage()
        .map_err(|_| unavailable())?
        .ok_or_else(unavailable)
}

fn get_token_from_storage() -> Result<Option<String>, JsValue> {
    token_storage()?
        .get_item(TOKEN_STORAGE_KEY)
        .map(|token| token.filter(|token| !token.is_empty()))
        .map_err(|_| JsValue::from_str("Failed to load the session from localStorage"))
}

fn save_token_to_storage(storage: &Storage, token: &str) -> Result<(), JsValue> {
    storage
        .set_item(TOKEN_STORAGE_KEY, token)
        .map_err(|_| JsValue::from_str("Failed to save the session to localStorage"))
}
