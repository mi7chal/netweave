use crate::config::OidcConfig;
use anyhow::Result;
use openidconnect::core::{CoreClient, CoreProviderMetadata, CoreResponseType};
use openidconnect::reqwest;
use openidconnect::{
    AuthorizationCode, ClientId, ClientSecret, CsrfToken, EndpointMaybeSet, EndpointNotSet,
    EndpointSet, IssuerUrl, Nonce, RedirectUrl, Scope,
};

fn issuer_candidates(discovery_url: &str) -> [String; 2] {
    let base = discovery_url
        .trim_end_matches(".well-known/openid-configuration")
        .trim_end_matches('/');
    [base.to_string(), format!("{base}/")]
}

#[derive(Clone)]
pub struct OidcService {
    client: CoreClient<
        EndpointSet,
        EndpointNotSet,
        EndpointNotSet,
        EndpointNotSet,
        EndpointMaybeSet,
        EndpointMaybeSet,
    >,
    http_client: reqwest::Client,
}

impl OidcService {
    pub async fn from_config(config: &OidcConfig) -> Result<Self> {
        // config.rs normalizes discovery_url to end with /.well-known/openid-configuration.
        let [without_slash, with_slash] = issuer_candidates(&config.discovery_url);

        let client_id = ClientId::new(config.client_id.clone());
        let client_secret = ClientSecret::new(config.client_secret.clone());
        let redirect_url = RedirectUrl::new(config.redirect_uri.clone())?;
        let http_client = reqwest::ClientBuilder::new()
            // Prevent SSRF vectors through automatic redirect following.
            .redirect(reqwest::redirect::Policy::none())
            .build()?;

        // Discover provider metadata, this automatically fetches the JWK set for signature verification
        let provider = match CoreProviderMetadata::discover_async(
            IssuerUrl::new(without_slash)?,
            &http_client,
        )
        .await
        {
            Ok(meta) => meta,
            Err(openidconnect::DiscoveryError::Validation(_)) => {
                CoreProviderMetadata::discover_async(IssuerUrl::new(with_slash)?, &http_client)
                    .await?
            }
            Err(err) => return Err(err.into()),
        };

        let client = CoreClient::from_provider_metadata(provider, client_id, Some(client_secret))
            .set_redirect_uri(redirect_url);

        Ok(Self {
            client,
            http_client,
        })
    }

    pub fn authorization_url(&self) -> (openidconnect::url::Url, CsrfToken, Nonce) {
        self.client
            .authorize_url(
                openidconnect::AuthenticationFlow::<CoreResponseType>::AuthorizationCode,
                CsrfToken::new_random,
                Nonce::new_random,
            )
            .add_scope(Scope::new("openid".to_string()))
            .add_scope(Scope::new("email".to_string()))
            .add_scope(Scope::new("profile".to_string()))
            .url()
    }

    pub async fn exchange_code(
        &self,
        code: String,
        nonce: &Nonce,
    ) -> Result<(
        openidconnect::core::CoreIdTokenClaims,
        openidconnect::core::CoreIdToken,
    )> {
        let token = self
            .client
            .exchange_code(AuthorizationCode::new(code))
            .map_err(|e| anyhow::anyhow!("OIDC configuration error: {e}"))?
            .request_async(&self.http_client)
            .await?;

        let id_token = token
            .extra_fields()
            .id_token()
            .ok_or_else(|| anyhow::anyhow!("Server did not return an ID token"))?;

        let claims = id_token.claims(&self.client.id_token_verifier(), nonce)?;
        Ok((claims.clone(), id_token.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{routing::get, Json, Router};
    use serde_json::json;

    async fn spawn_mock_oidc_server(
        issuer_suffix: &str,
        reported_issuer_override: Option<String>,
        trailing_slash: bool,
    ) -> String {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind mock OIDC server");
        let port = listener.local_addr().expect("local addr").port();
        let base_url = format!("http://127.0.0.1:{port}{issuer_suffix}");
        let issuer = reported_issuer_override.unwrap_or_else(|| {
            if trailing_slash {
                format!("{base_url}/")
            } else {
                base_url.clone()
            }
        });
        let well_known_path = format!("{issuer_suffix}/.well-known/openid-configuration");
        let jwks_uri = format!("{base_url}/jwks");
        let auth_uri = format!("{base_url}/auth");

        let app = Router::new()
            .route(
                &well_known_path,
                get(move || {
                    let issuer = issuer.clone();
                    let jwks_uri = jwks_uri.clone();
                    let auth_uri = auth_uri.clone();
                    async move {
                        Json(json!({
                            "issuer": issuer,
                            "authorization_endpoint": auth_uri,
                            "jwks_uri": jwks_uri,
                            "response_types_supported": ["code"],
                            "subject_types_supported": ["public"],
                            "id_token_signing_alg_values_supported": ["RS256"]
                        }))
                    }
                }),
            )
            .route(
                &format!("{issuer_suffix}/jwks"),
                get(|| async { Json(json!({ "keys": [] })) }),
            );

        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        format!("{base_url}/.well-known/openid-configuration")
    }

    fn test_config(discovery_url: String) -> OidcConfig {
        OidcConfig {
            client_id: "netweave".to_string(),
            client_secret: "secret".to_string(),
            discovery_url,
            redirect_uri: "http://localhost:8789/auth/callback".to_string(),
        }
    }

    #[test]
    fn issuer_candidates_handles_all_input_forms() {
        let expected = [
            "https://auth.example.dev/realms/lab".to_string(),
            "https://auth.example.dev/realms/lab/".to_string(),
        ];
        assert_eq!(
            issuer_candidates("https://auth.example.dev/realms/lab"),
            expected
        );
        assert_eq!(
            issuer_candidates("https://auth.example.dev/realms/lab/"),
            expected
        );
        assert_eq!(
            issuer_candidates(
                "https://auth.example.dev/realms/lab/.well-known/openid-configuration"
            ),
            expected
        );
    }

    #[tokio::test]
    async fn oidc_discovery_succeeds_without_trailing_slash_keycloak() {
        let discovery_url = spawn_mock_oidc_server("/realms/test", None, false).await;
        let result = OidcService::from_config(&test_config(discovery_url)).await;
        assert!(result.is_ok(), "expected Ok, got: {:?}", result.err());
    }

    #[tokio::test]
    async fn oidc_discovery_succeeds_with_trailing_slash_authentik() {
        let discovery_url = spawn_mock_oidc_server("/application/o/netweave", None, true).await;
        let result = OidcService::from_config(&test_config(discovery_url)).await;
        assert!(result.is_ok(), "expected Ok, got: {:?}", result.err());
    }

    #[tokio::test]
    async fn oidc_discovery_rejects_mismatched_issuer() {
        let discovery_url = spawn_mock_oidc_server(
            "/realms/test",
            Some("https://wrong.example.com".to_string()),
            false,
        )
        .await;
        let result = OidcService::from_config(&test_config(discovery_url)).await;
        assert!(result.is_err());
    }
}
