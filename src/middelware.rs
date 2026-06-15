use axum::{
    body::Body,
    http::{Request, Response, StatusCode},
    response::IntoResponse,
};
use axum_extra::extract::cookie::CookieJar;
use futures_util::future::BoxFuture;
use std::task::{Context, Poll};
use tower::{Layer, Service};

// 1. Define the Layer
#[derive(Clone)]
pub struct AdminAuthLayer;

impl<S> Layer<S> for AdminAuthLayer {
    type Service = AdminAuthService<S>;

    fn layer(&self, inner: S) -> Self::Service {
        AdminAuthService { inner }
    }
}

// 2. Define the Service
#[derive(Clone)]
pub struct AdminAuthService<S> {
    inner: S,
}

impl<S> Service<Request<Body>> for AdminAuthService<S>
where
    S: Service<Request<Body>, Response = Response<Body>> + Clone + Send + 'static,
    S::Future: Send + 'static,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = BoxFuture<'static, Result<Self::Response, Self::Error>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, req: Request<Body>) -> Self::Future {
        // Because Tower services can move between threads or be cloned,
        // we use standard cloning patterns for the inner service state.
        let mut inner = self.inner.clone();
        
        Box::pin(async move {
            // Extract cookies directly from the request headers
            let jar = CookieJar::from_headers(req.headers());
            
            // Look for the "pass_key" session identifier
            let authenticated = if let Some(cookie) = jar.get("pass_key") {
                // Change "admin_secret_key_2026" to your system's secure string or config variable
                cookie.value() == "admin_secret_key_2026"
            } else {
                false
            };

            if authenticated {
                // Pass-through: Valid key found, route to the target handler
                inner.call(req).await
            } else {
                // Short-circuit: Return an immediate authorization error response
                let error_response = (
                    StatusCode::UNAUTHORIZED,
                    "CRITICAL SECURITY ERROR: Invalid or missing administrative pass key.",
                )
                    .into_response();
                
                Ok(error_response)
            }
        })
    }
}