use std::collections::BTreeMap;
use extism_pdk::*;
use rs_plugin_common_interfaces::{video::{RsVideoCapabilities, RsVideoTranscodeJobPluginAction, RsVideoTranscodeJobPluginRequest, RsVideoTranscodeJobStatus}, CredentialType, PluginCredential, PluginInformation, PluginType, RsRequest};




#[plugin_fn]
pub fn infos() -> FnResult<Json<PluginInformation>> {
    Ok(Json(
        PluginInformation { name: "remote video convertor".into(), capabilities: vec![PluginType::VideoConvert], version: 1, publisher: "neckaros".into(), repo: Some("https://github.com/neckaros/plugin-video-convert-generic".to_string()), description: "Send link for remote conversion".into(), credential_kind: Some(CredentialType::Url), ..Default::default() }
    ))
}

#[plugin_fn]
pub fn get_convert_capabilities(Json(credentias): Json<PluginCredential>) -> FnResult<Json<RsVideoCapabilities>> {
    let url = credentias.login.ok_or(WithReturnCode(extism_pdk::Error::msg("No URL provided in credentials"), 400))?;
    let key = credentias.password;
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    if let Some(key) = key {
        headers.insert("Authorization".to_string(), format!("Bearer {}", key));
    }
    let req = HttpRequest {
        url: format!("{}/capabilities", url),
        headers,
        method: Some("GET".into()),
    };
    log!(LogLevel::Info, "Request capabilities:\nfrom: {}", url);
    let res = http::request::<()>(&req, None)?;

    if res.status_code() != 200 {
        log!(LogLevel::Error, "HTTP error ({}) {}: {}", url, res.status_code(), String::from_utf8_lossy(&res.body()));
        return Err(WithReturnCode(extism_pdk::Error::msg(format!("HTTP error {}: {}", res.status_code(), String::from_utf8_lossy(&res.body()))), 500));
    }

    let response: RsVideoCapabilities = res.json()
        .map_err(|e| WithReturnCode(extism_pdk::Error::msg(format!("JSON search parse error: {}\nBody:\n{}", e, String::from_utf8(res.body()).unwrap_or("no body".to_string()))), 500))?;

    Ok(Json(response))
}


#[plugin_fn]
pub fn convert(Json(job_request): Json<RsVideoTranscodeJobPluginRequest>) -> FnResult<Json<RsVideoTranscodeJobStatus>> {
    let url = job_request.credentials.login.ok_or(WithReturnCode(extism_pdk::Error::msg("No URL provided in credentials"), 400))?;
    let key = job_request.credentials.password;
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    if let Some(key) = key {
        headers.insert("Authorization".to_string(), format!("Bearer {}", key));
    }
    headers.insert("Content-Type".to_string(), "application/json".to_string());
    let req = HttpRequest {
        url: format!("{}/submit", url),
        headers,
        method: Some("POST".into()),
    };

    log!(LogLevel::Info, "Submit job request:\nfrom: POST {}\nrequest: {:?}", url, job_request.job);
    //Serialize to JSON bytes.
    let body_vec: Vec<u8> = Json(job_request.job).to_bytes()?;

    let res = http::request::<Vec<u8>>(&req, Some(body_vec))?;

    if res.status_code() != 200 {
        log!(LogLevel::Error, "HTTP error ({}) {}: {}", url, res.status_code(), String::from_utf8_lossy(&res.body()));
        return Err(WithReturnCode(extism_pdk::Error::msg(format!("HTTP error {}: {}", res.status_code(), String::from_utf8_lossy(&res.body()))), 500));
    }

    let response: RsVideoTranscodeJobStatus = res.json()
        .map_err(|e| WithReturnCode(extism_pdk::Error::msg(format!("JSON search parse error: {}\nBody:\n{}", e, String::from_utf8(res.body()).unwrap_or("no body".to_string()))), 500))?;

    Ok(Json(response))
}


#[plugin_fn]
pub fn convert_status(Json(action): Json<RsVideoTranscodeJobPluginAction>) -> FnResult<Json<RsVideoTranscodeJobStatus>> {
    let url = action.credentials.login.ok_or(WithReturnCode(extism_pdk::Error::msg("No URL provided in credentials"), 400))?;
    let key = action.credentials.password;
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    if let Some(key) = key {
        headers.insert("Authorization".to_string(), format!("Bearer {}", key));
    }
    let req = HttpRequest {
        url: format!("{}/{}/status", url, action.job_id),
        headers,
        method: Some("GET".into()),
    };
    log!(LogLevel::Info, "Request capabilities:\nfrom: {}", url);
    let res = http::request::<()>(&req, None)?;

    if res.status_code() != 200 {
        log!(LogLevel::Error, "HTTP error ({}) {}: {}", url, res.status_code(), String::from_utf8_lossy(&res.body()));
        return Err(WithReturnCode(extism_pdk::Error::msg(format!("HTTP error {}: {}", res.status_code(), String::from_utf8_lossy(&res.body()))), 500));
    }

    let response: RsVideoTranscodeJobStatus = res.json()
        .map_err(|e| WithReturnCode(extism_pdk::Error::msg(format!("JSON search parse error: {}\nBody:\n{}", e, String::from_utf8(res.body()).unwrap_or("no body".to_string()))), 500))?;

    Ok(Json(response))
}

#[plugin_fn]
pub fn convert_link(Json(action): Json<RsVideoTranscodeJobPluginAction>) -> FnResult<Json<RsRequest>> {
    let url = action.credentials.login.ok_or(WithReturnCode(extism_pdk::Error::msg("No URL provided in credentials"), 400))?;
    let key = action.credentials.password;
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    if let Some(key) = key {
        headers.insert("Authorization".to_string(), format!("Bearer {}", key));
    }
    let req = HttpRequest {
        url: format!("{}/{}/link", url, action.job_id),
        headers,
        method: Some("GET".into()),
    };
    log!(LogLevel::Info, "Request download:\nfrom: {}", url);
    let res = http::request::<()>(&req, None)?;

    if res.status_code() != 200 {
        log!(LogLevel::Error, "HTTP error ({}) {}: {}", url, res.status_code(), String::from_utf8_lossy(&res.body()));
        return Err(WithReturnCode(extism_pdk::Error::msg(format!("HTTP error {}: {}", res.status_code(), String::from_utf8_lossy(&res.body()))), 500));
    }

    let mut response: RsRequest = res.json()
        .map_err(|e| WithReturnCode(extism_pdk::Error::msg(format!("JSON download parse error: {}\nBody:\n{}", e, String::from_utf8(res.body()).unwrap_or("no body".to_string()))), 500))?;

    if response.url.starts_with("/") {
        response.url = format!("{}{}", url, response.url);
    }
    Ok(Json(response))
}


#[plugin_fn]
pub fn convert_clean(Json(action): Json<RsVideoTranscodeJobPluginAction>) -> FnResult<Json<RsVideoTranscodeJobStatus>> {
    let url = action.credentials.login.ok_or(WithReturnCode(extism_pdk::Error::msg("No URL provided in credentials"), 400))?;
    let key = action.credentials.password;
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    if let Some(key) = key {
        headers.insert("Authorization".to_string(), format!("Bearer {}", key));
    }
    let req = HttpRequest {
        url: format!("{}/{}/clean", url, action.job_id),
        headers,
        method: Some("GET".into()),
    };
    log!(LogLevel::Info, "Request clean:\nfrom: {}", url);
    let res = http::request::<()>(&req, None)?;

    if res.status_code() != 200 {
        log!(LogLevel::Error, "HTTP error ({}) {}: {}", url, res.status_code(), String::from_utf8_lossy(&res.body()));
        return Err(WithReturnCode(extism_pdk::Error::msg(format!("HTTP error {}: {}", res.status_code(), String::from_utf8_lossy(&res.body()))), 500));
    }

    let response: RsVideoTranscodeJobStatus = res.json()
        .map_err(|e| WithReturnCode(extism_pdk::Error::msg(format!("JSON download clean parse error: {}\nBody:\n{}", e, String::from_utf8(res.body()).unwrap_or("no body".to_string()))), 500))?;

    Ok(Json(response))
}