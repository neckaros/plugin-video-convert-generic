use extism_pdk::*;
use rs_plugin_common_interfaces::{
    video::{
        RsVideoCapabilities, RsVideoTranscodeCancelResponse, RsVideoTranscodeJobPluginAction,
        RsVideoTranscodeJobPluginRequest, RsVideoTranscodeJobStatus,
    },
    CredentialType, CustomParam, CustomParamTypes, PluginCredential, PluginInformation, PluginType,
    RsRequest,
};
use std::collections::BTreeMap;

/// The version Redseat shows for the plugin: the minor of the crate version
/// (0.N.0 is version N), so a release can't report an older number.
const PLUGIN_VERSION: u16 = parse_version(env!("CARGO_PKG_VERSION_MINOR"));

const fn parse_version(digits: &str) -> u16 {
    let bytes = digits.as_bytes();
    let mut value = 0u16;
    let mut i = 0;
    while i < bytes.len() {
        value = value * 10 + (bytes[i] - b'0') as u16;
        i += 1;
    }
    value
}

#[plugin_fn]
pub fn infos() -> FnResult<Json<PluginInformation>> {
    Ok(Json(PluginInformation {
        name: "remote video convertor".into(),
        capabilities: vec![PluginType::VideoConvert],
        version: PLUGIN_VERSION,
        publisher: "neckaros".into(),
        repo: Some("https://github.com/neckaros/plugin-video-convert-generic".to_string()),
        description: "Send link for remote conversion".into(),
        credential_kind: Some(CredentialType::Url),
        settings: vec![CustomParam {
            name: "maxConcurrentJobs".into(),
            param: CustomParamTypes::UInteger(None),
            description: Some(
                "Override the remote service concurrency limit. Leave empty to use the remote service value; 0 means unlimited."
                    .into(),
            ),
            required: false,
        }],
        ..Default::default()
    }))
}

/// What a service says when it refuses a job: FastAPI's `detail` when it is text, else
/// the body.
fn refusal_reason(body: &[u8]) -> String {
    serde_json::from_slice::<serde_json::Value>(body)
        .ok()
        .and_then(|value| value.get("detail")?.as_str().map(str::to_owned))
        .unwrap_or_else(|| String::from_utf8_lossy(body).into_owned())
}

fn endpoint_url(base_url: &str, path: &str) -> String {
    format!(
        "{}/{}",
        base_url.trim_end_matches('/'),
        path.trim_start_matches('/')
    )
}

fn read_max_concurrent_jobs_override(settings: &serde_json::Value) -> Option<u16> {
    settings
        .get("maxConcurrentJobs")
        .or_else(|| settings.get("max_concurrent_jobs"))
        .and_then(|value| match value {
            serde_json::Value::Number(number) => number.as_u64(),
            serde_json::Value::String(value) => value.trim().parse::<u64>().ok(),
            _ => None,
        })
        .and_then(|value| u16::try_from(value).ok())
}

#[plugin_fn]
pub fn get_convert_capabilities(
    Json(credentias): Json<PluginCredential>,
) -> FnResult<Json<RsVideoCapabilities>> {
    let max_concurrent_jobs_override = read_max_concurrent_jobs_override(&credentias.settings);
    let url = credentias.login.ok_or(WithReturnCode(
        extism_pdk::Error::msg("No URL provided in credentials"),
        400,
    ))?;
    let key = credentias.password;
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    if let Some(key) = key {
        headers.insert("Authorization".to_string(), format!("Bearer {}", key));
    }
    let req = HttpRequest {
        url: endpoint_url(&url, "capabilities"),
        headers,
        method: Some("GET".into()),
    };
    log!(LogLevel::Info, "Request capabilities:\nfrom: {}", url);
    let res = http::request::<()>(&req, None)?;

    if res.status_code() != 200 {
        log!(
            LogLevel::Error,
            "HTTP error ({}) {}: {}",
            url,
            res.status_code(),
            String::from_utf8_lossy(&res.body())
        );
        return Err(WithReturnCode(
            extism_pdk::Error::msg(format!(
                "HTTP error {}: {}",
                res.status_code(),
                String::from_utf8_lossy(&res.body())
            )),
            500,
        ));
    }

    let mut response: RsVideoCapabilities = res.json().map_err(|e| {
        WithReturnCode(
            extism_pdk::Error::msg(format!(
                "JSON search parse error: {}\nBody:\n{}",
                e,
                String::from_utf8(res.body()).unwrap_or("no body".to_string())
            )),
            500,
        )
    })?;
    if let Some(max_concurrent_jobs) = max_concurrent_jobs_override {
        response.max_concurrent_jobs = Some(max_concurrent_jobs);
    }

    Ok(Json(response))
}

#[plugin_fn]
pub fn convert(
    Json(job_request): Json<RsVideoTranscodeJobPluginRequest>,
) -> FnResult<Json<RsVideoTranscodeJobStatus>> {
    let url = job_request.credentials.login.ok_or(WithReturnCode(
        extism_pdk::Error::msg("No URL provided in credentials"),
        400,
    ))?;
    let key = job_request.credentials.password;
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    if let Some(key) = key {
        headers.insert("Authorization".to_string(), format!("Bearer {}", key));
    }
    headers.insert("Content-Type".to_string(), "application/json".to_string());
    let req = HttpRequest {
        url: endpoint_url(&url, "submit"),
        headers,
        method: Some("POST".into()),
    };

    log!(
        LogLevel::Info,
        "Submit job request:\nfrom: POST {}\nrequest: {:?}",
        url,
        job_request.job
    );
    //Serialize to JSON bytes.
    let body_vec: Vec<u8> = Json(job_request.job).to_bytes()?;

    let res = http::request::<Vec<u8>>(&req, Some(body_vec))?;

    if matches!(res.status_code(), 400 | 422) {
        let reason = refusal_reason(&res.body());
        log!(LogLevel::Error, "Job refused ({}): {}", url, reason);
        return Err(WithReturnCode(extism_pdk::Error::msg(reason), 400));
    }
    if res.status_code() != 200 {
        log!(
            LogLevel::Error,
            "HTTP error ({}) {}: {}",
            url,
            res.status_code(),
            String::from_utf8_lossy(&res.body())
        );
        return Err(WithReturnCode(
            extism_pdk::Error::msg(format!(
                "HTTP error {}: {}",
                res.status_code(),
                String::from_utf8_lossy(&res.body())
            )),
            500,
        ));
    }

    let response: RsVideoTranscodeJobStatus = res.json().map_err(|e| {
        WithReturnCode(
            extism_pdk::Error::msg(format!(
                "JSON search parse error: {}\nBody:\n{}",
                e,
                String::from_utf8(res.body()).unwrap_or("no body".to_string())
            )),
            500,
        )
    })?;

    Ok(Json(response))
}

#[plugin_fn]
pub fn convert_status(
    Json(action): Json<RsVideoTranscodeJobPluginAction>,
) -> FnResult<Json<RsVideoTranscodeJobStatus>> {
    let url = action.credentials.login.ok_or(WithReturnCode(
        extism_pdk::Error::msg("No URL provided in credentials"),
        400,
    ))?;
    let key = action.credentials.password;
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    if let Some(key) = key {
        headers.insert("Authorization".to_string(), format!("Bearer {}", key));
    }
    let req = HttpRequest {
        url: endpoint_url(&url, &format!("{}/status", action.job_id)),
        headers,
        method: Some("GET".into()),
    };
    log!(
        LogLevel::Info,
        "Request convert status:\nfrom: {}\njob: {}",
        url,
        action.job_id
    );
    let res = http::request::<()>(&req, None)?;

    if res.status_code() != 200 {
        log!(
            LogLevel::Error,
            "HTTP error ({}) {}: {}",
            url,
            res.status_code(),
            String::from_utf8_lossy(&res.body())
        );
        return Err(WithReturnCode(
            extism_pdk::Error::msg(format!(
                "HTTP error {}: {}",
                res.status_code(),
                String::from_utf8_lossy(&res.body())
            )),
            500,
        ));
    }

    let response: RsVideoTranscodeJobStatus = res.json().map_err(|e| {
        WithReturnCode(
            extism_pdk::Error::msg(format!(
                "JSON search parse error: {}\nBody:\n{}",
                e,
                String::from_utf8(res.body()).unwrap_or("no body".to_string())
            )),
            500,
        )
    })?;

    Ok(Json(response))
}

#[plugin_fn]
pub fn convert_link(
    Json(action): Json<RsVideoTranscodeJobPluginAction>,
) -> FnResult<Json<RsRequest>> {
    let url = action.credentials.login.ok_or(WithReturnCode(
        extism_pdk::Error::msg("No URL provided in credentials"),
        400,
    ))?;
    let key = action.credentials.password;
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    if let Some(key) = key {
        headers.insert("Authorization".to_string(), format!("Bearer {}", key));
    }
    let req = HttpRequest {
        url: endpoint_url(&url, &format!("{}/link", action.job_id)),
        headers,
        method: Some("GET".into()),
    };
    log!(LogLevel::Info, "Request download:\nfrom: {}", url);
    let res = http::request::<()>(&req, None)?;

    if res.status_code() != 200 {
        log!(
            LogLevel::Error,
            "HTTP error ({}) {}: {}",
            url,
            res.status_code(),
            String::from_utf8_lossy(&res.body())
        );
        return Err(WithReturnCode(
            extism_pdk::Error::msg(format!(
                "HTTP error {}: {}",
                res.status_code(),
                String::from_utf8_lossy(&res.body())
            )),
            500,
        ));
    }

    let mut response: RsRequest = res.json().map_err(|e| {
        WithReturnCode(
            extism_pdk::Error::msg(format!(
                "JSON download parse error: {}\nBody:\n{}",
                e,
                String::from_utf8(res.body()).unwrap_or("no body".to_string())
            )),
            500,
        )
    })?;

    if response.url.starts_with("/") {
        response.url = format!("{}{}", url.trim_end_matches('/'), response.url);
    }
    Ok(Json(response))
}

#[plugin_fn]
pub fn convert_clean(
    Json(action): Json<RsVideoTranscodeJobPluginAction>,
) -> FnResult<Json<RsVideoTranscodeJobStatus>> {
    let url = action.credentials.login.ok_or(WithReturnCode(
        extism_pdk::Error::msg("No URL provided in credentials"),
        400,
    ))?;
    let key = action.credentials.password;
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    if let Some(key) = key {
        headers.insert("Authorization".to_string(), format!("Bearer {}", key));
    }
    let req = HttpRequest {
        url: endpoint_url(&url, &format!("{}/clean", action.job_id)),
        headers,
        method: Some("GET".into()),
    };
    log!(LogLevel::Info, "Request clean:\nfrom: {}", url);
    let res = http::request::<()>(&req, None)?;

    if res.status_code() != 200 {
        log!(
            LogLevel::Error,
            "HTTP error ({}) {}: {}",
            url,
            res.status_code(),
            String::from_utf8_lossy(&res.body())
        );
        return Err(WithReturnCode(
            extism_pdk::Error::msg(format!(
                "HTTP error {}: {}",
                res.status_code(),
                String::from_utf8_lossy(&res.body())
            )),
            500,
        ));
    }

    let response: RsVideoTranscodeJobStatus = res.json().map_err(|e| {
        WithReturnCode(
            extism_pdk::Error::msg(format!(
                "JSON download clean parse error: {}\nBody:\n{}",
                e,
                String::from_utf8(res.body()).unwrap_or("no body".to_string())
            )),
            500,
        )
    })?;

    Ok(Json(response))
}

/// Cancels a job under way: `POST {url}/{job}/cancel`. A service without the route, or
/// that no longer has the job, answers 404: `notfound`.
#[plugin_fn]
pub fn convert_cancel(
    Json(action): Json<RsVideoTranscodeJobPluginAction>,
) -> FnResult<Json<RsVideoTranscodeCancelResponse>> {
    let url = action.credentials.login.ok_or(WithReturnCode(
        extism_pdk::Error::msg("No URL provided in credentials"),
        400,
    ))?;
    let key = action.credentials.password;
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    if let Some(key) = key {
        headers.insert("Authorization".to_string(), format!("Bearer {}", key));
    }
    let req = HttpRequest {
        url: endpoint_url(&url, &format!("{}/cancel", action.job_id)),
        headers,
        method: Some("POST".into()),
    };
    log!(
        LogLevel::Info,
        "Request cancel:
from: {}
job: {}",
        url,
        action.job_id
    );
    let res = http::request::<()>(&req, None)?;
    match res.status_code() {
        200 => Ok(Json(RsVideoTranscodeCancelResponse::Cancelled)),
        404 => Ok(Json(RsVideoTranscodeCancelResponse::NotFound)),
        code => {
            log!(
                LogLevel::Error,
                "HTTP error ({}) {}: {}",
                url,
                code,
                String::from_utf8_lossy(&res.body())
            );
            Err(WithReturnCode(
                extism_pdk::Error::msg(format!(
                    "HTTP error {}: {}",
                    code,
                    String::from_utf8_lossy(&res.body())
                )),
                500,
            ))
        }
    }
}
