//! API integration and unit tests.
//! Integration tests require DATABASE_URL and a running Postgres.
//! Run integration tests with: `cargo test --test api -- --ignored`

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use netweave::config::Config;
use serde_json::{json, Value};
use sqlx::postgres::PgPoolOptions;
use std::env;
use tokio::sync::Mutex;
use tower::{Service, ServiceExt};
use uuid::Uuid;

static ENV_LOCK: Mutex<()> = Mutex::const_new(());

const TEST_ADMIN_USER: &str = "integration-admin";
const TEST_ADMIN_PASSWORD: &str = "integration-admin-password";

fn unique_suffix() -> String {
    Uuid::now_v7().simple().to_string()[20..].to_string()
}

async fn admin_service_and_cookie() -> (
    tower::util::BoxCloneService<Request<Body>, axum::response::Response, std::convert::Infallible>,
    String,
) {
    env::set_var("DEFAULT_ADMIN_USER", TEST_ADMIN_USER);
    env::set_var("DEFAULT_ADMIN_PASSWORD", TEST_ADMIN_PASSWORD);
    let mut service = app_service().await;
    let cookie = login(&mut service, TEST_ADMIN_USER, TEST_ADMIN_PASSWORD).await;
    (service, cookie)
}

async fn app_service(
) -> tower::util::BoxCloneService<Request<Body>, axum::response::Response, std::convert::Infallible>
{
    dotenvy::dotenv().ok();
    let db_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set for integration tests");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await
        .expect("connect to test DB");

    let config = Config::from_env().expect("load config");
    let state = netweave::create_state(config, pool, None)
        .await
        .expect("create_state");
    netweave::create_app(state)
        .await
        .expect("create_app")
        .into_service()
        .boxed_clone()
}

async fn response_json(response: axum::response::Response) -> Value {
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("read body");
    serde_json::from_slice(&body).expect("response JSON")
}

fn session_cookie(response: &axum::response::Response) -> String {
    let raw = response
        .headers()
        .get(header::SET_COOKIE)
        .expect("response should set session cookie")
        .to_str()
        .expect("cookie must be utf-8");
    raw.split(';')
        .next()
        .expect("cookie should contain key=value")
        .to_string()
}

async fn login(
    service: &mut tower::util::BoxCloneService<
        Request<Body>,
        axum::response::Response,
        std::convert::Infallible,
    >,
    username: &str,
    password: &str,
) -> String {
    let req = Request::post("http://localhost/api/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({
                "username": username,
                "password": password
            })
            .to_string(),
        ))
        .expect("build login request");
    let response = service
        .ready()
        .await
        .expect("service ready")
        .call(req)
        .await
        .expect("login call");
    assert_eq!(response.status(), StatusCode::OK);
    session_cookie(&response)
}

// ===========================================================================
// Integration Tests (Require DATABASE_URL and running Postgres)
// ===========================================================================

#[tokio::test]
#[ignore = "requires DATABASE_URL and running Postgres"]
async fn unauthenticated_protected_route_returns_401() {
    let _guard = ENV_LOCK.lock().await;
    let mut service = app_service().await;

    let req = Request::get("http://localhost/api/services")
        .body(Body::empty())
        .expect("build request");
    let response = service.ready().await.unwrap().call(req).await.unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
#[ignore = "requires DATABASE_URL and running Postgres"]
async fn public_settings_returns_only_public_keys() {
    let _guard = ENV_LOCK.lock().await;
    let mut service = app_service().await;

    let req = Request::get("http://localhost/api/settings/public")
        .body(Body::empty())
        .expect("build request");
    let response = service.ready().await.unwrap().call(req).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let json = response_json(response).await;
    let object = json
        .as_object()
        .expect("public settings response should be an object");

    assert!(
        !object.contains_key("oidc_auto_import"),
        "non-public settings must not be exposed"
    );
    assert!(
        object.keys().all(|k| k == "homepage_public"),
        "only homepage_public should be returned"
    );
}

#[tokio::test]
#[ignore = "requires DATABASE_URL and running Postgres"]
async fn admin_can_update_settings_via_authenticated_flow() {
    let _guard = ENV_LOCK.lock().await;
    let (mut service, cookie) = admin_service_and_cookie().await;

    let update_req = Request::put("http://localhost/api/settings")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, cookie)
        .body(Body::from(json!({ "homepage_public": true }).to_string()))
        .expect("build update request");
    let update_resp = service
        .ready()
        .await
        .expect("service ready")
        .call(update_req)
        .await
        .expect("settings update call");

    assert_eq!(update_resp.status(), StatusCode::OK);
    let updated_json = response_json(update_resp).await;
    assert_eq!(
        updated_json.get("homepage_public"),
        Some(&Value::String("true".to_string()))
    );
}

#[tokio::test]
#[ignore = "requires DATABASE_URL and running Postgres"]
async fn authenticated_me_returns_logged_in_user() {
    let _guard = ENV_LOCK.lock().await;
    let (mut service, cookie) = admin_service_and_cookie().await;

    let me_req = Request::get("http://localhost/api/auth/me")
        .header(header::COOKIE, cookie)
        .body(Body::empty())
        .expect("build me request");
    let me_resp = service
        .ready()
        .await
        .expect("service ready")
        .call(me_req)
        .await
        .expect("me call");

    assert_eq!(me_resp.status(), StatusCode::OK);
    let me_json = response_json(me_resp).await;
    assert_eq!(
        me_json.get("username"),
        Some(&Value::String(TEST_ADMIN_USER.to_string()))
    );
    assert_eq!(
        me_json.get("role"),
        Some(&Value::String("ADMIN".to_string()))
    );
}

#[tokio::test]
#[ignore = "requires DATABASE_URL and running Postgres"]
async fn me_without_session_returns_401() {
    let _guard = ENV_LOCK.lock().await;
    let mut service = app_service().await;

    let me_req = Request::get("http://localhost/api/auth/me")
        .body(Body::empty())
        .expect("build me request");
    let me_resp = service
        .ready()
        .await
        .expect("service ready")
        .call(me_req)
        .await
        .expect("me call");

    assert_eq!(me_resp.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
#[ignore = "requires DATABASE_URL and running Postgres"]
async fn viewer_user_is_forbidden_from_admin_routes() {
    let _guard = ENV_LOCK.lock().await;
    let viewer_user = format!("viewer-{}", unique_suffix());
    let viewer_pass = "integration-viewer-password";
    let (mut service, admin_cookie) = admin_service_and_cookie().await;

    let create_viewer_req = Request::post("http://localhost/api/users")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, admin_cookie)
        .body(Body::from(
            json!({
                "username": viewer_user,
                "email": format!("{}@example.com", viewer_user),
                "role": "VIEWER",
                "password": viewer_pass,
                "is_active": true
            })
            .to_string(),
        ))
        .expect("build create viewer request");
    let create_viewer_resp = service
        .ready()
        .await
        .expect("service ready")
        .call(create_viewer_req)
        .await
        .expect("create viewer call");
    assert_eq!(create_viewer_resp.status(), StatusCode::OK);

    let viewer_cookie = login(&mut service, &viewer_user, viewer_pass).await;

    let forbidden_req = Request::get("http://localhost/api/settings")
        .header(header::COOKIE, viewer_cookie)
        .body(Body::empty())
        .expect("build forbidden route request");
    let forbidden_resp = service
        .ready()
        .await
        .expect("service ready")
        .call(forbidden_req)
        .await
        .expect("forbidden route call");

    assert_eq!(forbidden_resp.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
#[ignore = "requires DATABASE_URL and running Postgres"]
async fn unauthenticated_dashboard_only_returns_public_services() {
    let _guard = ENV_LOCK.lock().await;
    let mut service = app_service().await;

    let req = Request::get("http://localhost/api/dashboard")
        .body(Body::empty())
        .expect("build unauthenticated dashboard request");

    let resp = service
        .ready()
        .await
        .expect("service ready")
        .call(req)
        .await
        .expect("call dashboard");

    assert_eq!(resp.status(), StatusCode::OK);
    let json = response_json(resp).await;
    let services = json
        .get("services")
        .and_then(|s| s.as_array())
        .expect("services array in dashboard");

    for svc in services {
        assert_eq!(
            svc.get("is_public").and_then(|v| v.as_bool()),
            Some(true),
            "Unauthenticated dashboard must never leak private services"
        );
    }
}

#[tokio::test]
#[ignore = "requires DATABASE_URL and running Postgres"]
async fn duplicate_username_registration_is_rejected_with_conflict() {
    let _guard = ENV_LOCK.lock().await;
    let suffix = unique_suffix();
    let (mut service, admin_cookie) = admin_service_and_cookie().await;

    let create_dup_req = Request::post("http://localhost/api/users")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, admin_cookie)
        .body(Body::from(
            json!({
                "username": TEST_ADMIN_USER,
                "email": format!("unique-{}@example.com", suffix),
                "role": "VIEWER",
                "password": "some-password",
                "is_active": true
            })
            .to_string(),
        ))
        .expect("build duplicate user request");

    let create_dup_resp = service
        .ready()
        .await
        .expect("service ready")
        .call(create_dup_req)
        .await
        .expect("call duplicate user create");

    assert_eq!(
        create_dup_resp.status(),
        StatusCode::CONFLICT,
        "Duplicate username creation must return 409 Conflict"
    );
}

#[tokio::test]
#[ignore = "requires DATABASE_URL and running Postgres"]
async fn last_admin_protection_prevents_deleting_or_demoting_only_admin() {
    let _guard = ENV_LOCK.lock().await;
    let (mut service, admin_cookie) = admin_service_and_cookie().await;

    // Get current user ID
    let me_req = Request::get("http://localhost/api/auth/me")
        .header(header::COOKIE, &admin_cookie)
        .body(Body::empty())
        .expect("build me request");
    let me_resp = service
        .ready()
        .await
        .expect("service ready")
        .call(me_req)
        .await
        .expect("call me");
    let me_json = response_json(me_resp).await;
    let user_id = me_json
        .get("id")
        .and_then(|v| v.as_str())
        .expect("admin user id");

    // Attempting to delete the last active admin must be forbidden
    let delete_req = Request::delete(format!("http://localhost/api/users/{}", user_id))
        .header(header::COOKIE, &admin_cookie)
        .body(Body::empty())
        .expect("build delete request");
    let delete_resp = service
        .ready()
        .await
        .expect("service ready")
        .call(delete_req)
        .await
        .expect("call delete");

    assert_eq!(
        delete_resp.status(),
        StatusCode::FORBIDDEN,
        "Deleting the last admin must return 403 Forbidden"
    );
}

#[tokio::test]
#[ignore = "requires DATABASE_URL and running Postgres"]
async fn ip_conflict_returns_409() {
    let _guard = ENV_LOCK.lock().await;
    let suffix = unique_suffix();
    let (mut service, admin_cookie) = admin_service_and_cookie().await;

    // Create a test network
    let net_req = Request::post("http://localhost/api/networks")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, &admin_cookie)
        .body(Body::from(
            json!({
                "name": format!("net-{}", suffix),
                "cidr": "10.99.0.0/24"
            })
            .to_string(),
        ))
        .expect("build network create request");
    let net_resp = service
        .ready()
        .await
        .expect("service ready")
        .call(net_req)
        .await
        .expect("call network create");
    let network_id: Value = response_json(net_resp).await;
    let network_id = network_id.as_str().expect("network id");

    // Assign IP 10.99.0.5 first time
    let ip_payload = json!({
        "ip_address": "10.99.0.5",
        "is_static": true
    });
    let create_ip_req = Request::post(format!("http://localhost/api/networks/{}/ips", network_id))
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, &admin_cookie)
        .body(Body::from(ip_payload.to_string()))
        .expect("build ip create request");
    let ip_resp = service
        .ready()
        .await
        .expect("service ready")
        .call(create_ip_req)
        .await
        .expect("call ip create");
    assert_eq!(ip_resp.status(), StatusCode::OK);

    // Assigning same IP second time to another interface / in same network must return 409
    let conflict_ip_req =
        Request::post(format!("http://localhost/api/networks/{}/ips", network_id))
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::COOKIE, &admin_cookie)
            .body(Body::from(ip_payload.to_string()))
            .expect("build conflicting ip create request");
    let conflict_ip_resp = service
        .ready()
        .await
        .expect("service ready")
        .call(conflict_ip_req)
        .await
        .expect("call conflicting ip create");
    assert_eq!(
        conflict_ip_resp.status(),
        StatusCode::CONFLICT,
        "Conflicting IP assignment must return 409 Conflict"
    );
}

#[tokio::test]
#[ignore = "requires DATABASE_URL and running Postgres"]
async fn device_search_ilike_matches_case_insensitively() {
    let _guard = ENV_LOCK.lock().await;
    let (mut service, admin_cookie) = admin_service_and_cookie().await;

    let hostname = format!("srv-{}", unique_suffix());
    let dev_req = Request::post("http://localhost/api/devices")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, &admin_cookie)
        .body(Body::from(
            json!({
                "hostname": hostname,
                "device_type": "VM",
                "os_info": "Debian 12"
            })
            .to_string(),
        ))
        .expect("build device create request");
    let dev_resp = service
        .ready()
        .await
        .expect("service ready")
        .call(dev_req)
        .await
        .expect("call device create");
    assert_eq!(dev_resp.status(), StatusCode::OK);

    // Search with lowercase "vm" should match uppercase "VM" in DB due to ILIKE
    let search_req = Request::get("http://localhost/api/devices?q=vm")
        .header(header::COOKIE, &admin_cookie)
        .body(Body::empty())
        .expect("build search request");
    let search_resp = service
        .ready()
        .await
        .expect("service ready")
        .call(search_req)
        .await
        .expect("call search");
    assert_eq!(search_resp.status(), StatusCode::OK);
    let search_json = response_json(search_resp).await;
    let list = search_json.as_array().expect("device list array");
    assert!(list
        .iter()
        .any(|d| d.get("hostname").and_then(|h| h.as_str()) == Some(&hostname)));
}

#[tokio::test]
#[ignore = "requires DATABASE_URL and running Postgres"]
async fn settings_toggles_oidc_auto_import_and_network_counts_ips() {
    let _guard = ENV_LOCK.lock().await;
    let suffix = unique_suffix();
    let (mut service, admin_cookie) = admin_service_and_cookie().await;

    // Toggle oidc_auto_import on and off
    for expected in [true, false] {
        let req = Request::put("http://localhost/api/settings")
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::COOKIE, &admin_cookie)
            .body(Body::from(
                json!({ "oidc_auto_import": expected }).to_string(),
            ))
            .expect("build settings update");
        let resp = service.ready().await.unwrap().call(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let body = response_json(resp).await;
        assert_eq!(
            body.get("oidc_auto_import").and_then(|v| v.as_str()),
            Some(if expected { "true" } else { "false" })
        );
    }

    // Create a network with DNS servers as a JSON array and assign an IP
    let net_name = format!("net-count-{}", suffix);
    let create_net = Request::post("http://localhost/api/networks")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, &admin_cookie)
        .body(Body::from(
            json!({
                "name": net_name,
                "cidr": "10.98.0.0/24",
                "dns_servers": ["1.1.1.1", "9.9.9.9"]
            })
            .to_string(),
        ))
        .unwrap();
    let net_resp = service
        .ready()
        .await
        .unwrap()
        .call(create_net)
        .await
        .unwrap();
    assert_eq!(net_resp.status(), StatusCode::OK);
    let network_id = response_json(net_resp).await;
    let network_id = network_id.as_str().expect("network id");

    let assign_ip = Request::post(format!("http://localhost/api/networks/{}/ips", network_id))
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, &admin_cookie)
        .body(Body::from(
            json!({ "ip_address": "10.98.0.10", "is_static": true }).to_string(),
        ))
        .unwrap();
    let ip_resp = service
        .ready()
        .await
        .unwrap()
        .call(assign_ip)
        .await
        .unwrap();
    assert_eq!(ip_resp.status(), StatusCode::OK);

    let list_nets = Request::get("http://localhost/api/networks")
        .header(header::COOKIE, &admin_cookie)
        .body(Body::empty())
        .unwrap();
    let list_resp = service
        .ready()
        .await
        .unwrap()
        .call(list_nets)
        .await
        .unwrap();
    assert_eq!(list_resp.status(), StatusCode::OK);
    let nets = response_json(list_resp).await;
    let net = nets
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n.get("id").and_then(|v| v.as_str()) == Some(network_id))
        .expect("created network present");
    assert_eq!(
        net.get("assigned_ip_count").and_then(|v| v.as_i64()),
        Some(1)
    );
    assert_eq!(
        net.get("dns_servers")
            .and_then(|v| v.as_array())
            .map(|a| a.len()),
        Some(2)
    );
}

#[tokio::test]
#[ignore = "requires DATABASE_URL and running Postgres"]
async fn deleting_device_preserves_linked_service() {
    let _guard = ENV_LOCK.lock().await;
    let suffix = unique_suffix();
    let (mut service, admin_cookie) = admin_service_and_cookie().await;

    let dev_req = Request::post("http://localhost/api/devices")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, &admin_cookie)
        .body(Body::from(
            json!({ "hostname": format!("node-{}", suffix), "device_type": "PHYSICAL" })
                .to_string(),
        ))
        .unwrap();
    let dev_id = response_json(service.ready().await.unwrap().call(dev_req).await.unwrap()).await;
    let dev_id = dev_id.as_str().expect("device id");

    let srv_req = Request::post("http://localhost/api/services")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, &admin_cookie)
        .body(Body::from(
            json!({
                "name": format!("svc-{}", suffix),
                "base_url": "http://10.0.0.5:8080",
                "device_id": dev_id,
                "is_public": true
            })
            .to_string(),
        ))
        .unwrap();
    let srv_id = response_json(service.ready().await.unwrap().call(srv_req).await.unwrap()).await;
    let srv_id = srv_id.as_str().expect("service id");

    let del_req = Request::delete(format!("http://localhost/api/devices/{}", dev_id))
        .header(header::COOKIE, &admin_cookie)
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        service
            .ready()
            .await
            .unwrap()
            .call(del_req)
            .await
            .unwrap()
            .status(),
        StatusCode::NO_CONTENT
    );

    let get_srv = Request::get(format!("http://localhost/api/services/{}", srv_id))
        .header(header::COOKIE, &admin_cookie)
        .body(Body::empty())
        .unwrap();
    let srv_resp = service.ready().await.unwrap().call(get_srv).await.unwrap();
    assert_eq!(srv_resp.status(), StatusCode::OK);
    let srv_json = response_json(srv_resp).await;
    assert!(srv_json.get("device_id").is_some_and(|v| v.is_null()));
}

#[tokio::test]
#[ignore = "requires DATABASE_URL and running Postgres"]
async fn oidc_link_is_auth_only_and_users_update_ignores_auth_subject_id() {
    let _guard = ENV_LOCK.lock().await;
    let suffix = unique_suffix();
    let (mut service, admin_cookie) = admin_service_and_cookie().await;

    // 1. Unauthenticated /api/auth/link returns 401.
    let unauth_link = Request::get("http://localhost/api/auth/link")
        .body(Body::empty())
        .unwrap();
    let unauth_resp = service
        .ready()
        .await
        .unwrap()
        .call(unauth_link)
        .await
        .unwrap();
    assert_eq!(unauth_resp.status(), StatusCode::UNAUTHORIZED);

    // 2. /api/auth/me exposes oidc_linked boolean.
    let me_req = Request::get("http://localhost/api/auth/me")
        .header(header::COOKIE, &admin_cookie)
        .body(Body::empty())
        .unwrap();
    let me_resp = service.ready().await.unwrap().call(me_req).await.unwrap();
    assert_eq!(me_resp.status(), StatusCode::OK);
    let me_json = response_json(me_resp).await;
    assert!(me_json
        .get("oidc_linked")
        .and_then(|v| v.as_bool())
        .is_some());

    // 3. Admins cannot assign auth_subject_id to another user via PUT /api/users/{id}.
    let viewer_name = format!("link-viewer-{}", suffix);
    let create_req = Request::post("http://localhost/api/users")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, &admin_cookie)
        .body(Body::from(
            json!({
                "username": viewer_name,
                "email": format!("{}@example.com", viewer_name),
                "role": "VIEWER",
                "password": "viewer-password-123",
                "is_active": true
            })
            .to_string(),
        ))
        .unwrap();
    let viewer_id = response_json(
        service
            .ready()
            .await
            .unwrap()
            .call(create_req)
            .await
            .unwrap(),
    )
    .await;
    let viewer_id = viewer_id.as_str().expect("viewer id");

    let spoofed_sub = format!("sub-{}", suffix);
    let update_req = Request::put(format!("http://localhost/api/users/{}", viewer_id))
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, &admin_cookie)
        .body(Body::from(
            json!({ "auth_subject_id": spoofed_sub }).to_string(),
        ))
        .unwrap();
    let update_resp = service
        .ready()
        .await
        .unwrap()
        .call(update_req)
        .await
        .unwrap();
    assert_eq!(update_resp.status(), StatusCode::OK);

    let get_req = Request::get(format!("http://localhost/api/users/{}", viewer_id))
        .header(header::COOKIE, &admin_cookie)
        .body(Body::empty())
        .unwrap();
    let user_json =
        response_json(service.ready().await.unwrap().call(get_req).await.unwrap()).await;
    assert!(
        user_json
            .get("auth_subject_id")
            .is_some_and(|v| v.is_null()),
        "PUT /api/users/{{id}} must not set auth_subject_id"
    );

    // 4. link_auth_subject_id is atomic and rejects duplicate subjects across users.
    dotenvy::dotenv().ok();
    let db_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&db_url)
        .await
        .unwrap();
    let db = netweave::db::Db::new(pool);
    let viewer_uuid = Uuid::parse_str(viewer_id).unwrap();

    assert!(db
        .link_auth_subject_id(viewer_uuid, &spoofed_sub)
        .await
        .unwrap());
    // Already-linked account must not be overwritten.
    assert!(!db
        .link_auth_subject_id(viewer_uuid, &format!("{}-other", spoofed_sub))
        .await
        .unwrap());

    let second_name = format!("link-viewer-2-{}", suffix);
    let second_id = db
        .create_user(
            &second_name,
            &format!("{}@example.com", second_name),
            None,
            "VIEWER",
            true,
        )
        .await
        .unwrap();
    let dup_err = db
        .link_auth_subject_id(second_id, &spoofed_sub)
        .await
        .unwrap_err();
    assert!(
        dup_err
            .to_string()
            .contains("OIDC subject ID already linked"),
        "unexpected error: {dup_err}"
    );
}
