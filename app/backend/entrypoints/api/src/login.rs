//! Finds out which analyst sends each request.

use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use lambda_http::RequestExt;

use crate::error::ApiError;

/// Where the name of the analyst comes from.
#[derive(Debug, Clone, Copy)]
pub enum Login {
    /// API Gateway already checked the Cognito token and sends its claims.
    ApiGateway,
    /// Always local-analyst. Only for running with fakes.
    Local,
}

/// The analyst who sent the request. A route reads it with `Extension`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Analyst(pub String);

/// Stops every request without a login before it reaches a route.
pub async fn identify(
    State(login): State<Login>,
    mut request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let name = match login {
        Login::ApiGateway => username(&request).ok_or(ApiError::Unauthorized)?,
        Login::Local => "local-analyst".to_owned(),
    };
    request.extensions_mut().insert(Analyst(name));
    Ok(next.run(request).await)
}

/// The username claim exists only in the access token. The ID token uses
/// another name, so it does not work here.
fn username(request: &Request) -> Option<String> {
    let context = request.request_context_ref()?;
    let claims = &context.authorizer()?.jwt.as_ref()?.claims;
    claims
        .get("username")
        .filter(|name| !name.is_empty())
        .cloned()
}

#[cfg(test)]
mod tests {
    use axum::{
        Extension, Router,
        body::{Body, to_bytes},
        http::StatusCode,
        middleware::from_fn_with_state,
        routing::get,
    };
    use serde_json::{Value, json};
    use tower::ServiceExt;

    use super::*;

    /// A request as it arrives from API Gateway, with these token claims.
    fn from_api_gateway(authorizer: Value) -> Request {
        let event = json!({
            "version": "2.0",
            "routeKey": "$default",
            "rawPath": "/",
            "rawQueryString": "",
            "headers": { "username": "from-header", "x-analyst": "from-header" },
            "requestContext": {
                "authorizer": authorizer,
                "http": {
                    "method": "GET",
                    "path": "/",
                    "protocol": "HTTP/1.1",
                    "sourceIp": "127.0.0.1",
                    "userAgent": "test"
                },
                "stage": "$default",
                "timeEpoch": 0
            },
            "isBase64Encoded": false
        });
        let request = lambda_http::request::from_str(&event.to_string()).unwrap();
        request.map(|_| Body::empty())
    }

    /// Returns the status and the name that a route would see.
    async fn send(login: Login, request: Request) -> (StatusCode, String) {
        let app = Router::new()
            .route(
                "/",
                get(async |Extension(analyst): Extension<Analyst>| analyst.0),
            )
            .layer(from_fn_with_state(login, identify));
        let response = app.oneshot(request).await.unwrap();
        let status = response.status();
        let body = to_bytes(response.into_body(), 1024).await.unwrap();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    #[tokio::test]
    async fn the_name_comes_from_the_access_token() {
        let claims = json!({ "jwt": { "claims": { "username": "ana" }, "scopes": null } });
        let answer = send(Login::ApiGateway, from_api_gateway(claims)).await;
        assert_eq!(answer, (StatusCode::OK, "ana".into()));
    }

    #[tokio::test]
    async fn a_request_without_a_username_is_unauthorized() {
        let id_token = json!({ "cognito:username": "ana" });
        for request in [
            Request::new(Body::empty()),
            from_api_gateway(json!({})),
            from_api_gateway(json!({ "jwt": { "claims": {}, "scopes": null } })),
            from_api_gateway(json!({ "jwt": { "claims": { "username": "" }, "scopes": null } })),
            from_api_gateway(json!({ "jwt": { "claims": id_token, "scopes": null } })),
        ] {
            let (status, body) = send(Login::ApiGateway, request).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED);
            assert_eq!(body, r#"{"code":"unauthorized"}"#);
        }
    }

    #[tokio::test]
    async fn the_local_login_has_a_fixed_name() {
        let answer = send(Login::Local, Request::new(Body::empty())).await;
        assert_eq!(answer, (StatusCode::OK, "local-analyst".into()));
    }
}
