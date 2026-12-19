#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use tauri::{Manager, ipc::Channel};
use futures_util::StreamExt;
#[derive(serde::Serialize)]
struct Part { status: Option<u16>, chunk: Option<Vec<u8>>, done: Option<bool>, error: Option<String> }
#[tauri::command]
fn save_api_key(key:String) -> Result<(),String> {
 #[cfg(windows)]
 { let entry=keyring::Entry::new("AERO AI","TokenRouter").map_err(|e|e.to_string())?;
   if key.is_empty(){return Err("Enter an API key".into())}
   entry.set_password(&key).map_err(|e|e.to_string())?; }
 #[cfg(not(windows))]
 { let _=key; return Err("Secure key storage is currently available on Windows only".into()); }
 Ok(())
}
fn stored_key() -> String {
 #[cfg(windows)]
 { return keyring::Entry::new("AERO AI","TokenRouter").ok().and_then(|e|e.get_password().ok()).unwrap_or_default(); }
 #[cfg(not(windows))]
 { String::new() }
}
#[tauri::command]
async fn proxy_request(route:String,key:String,body:String,channel:Channel<Part>) -> Result<(),String> {
 let endpoint=match route.as_str(){"/api/models"=>"models","/api/chat"=>"chat/completions",_=>return Err("Invalid route".into())};
 let key=if key.is_empty(){std::env::var("TOKENROUTER_API_KEY").unwrap_or_else(|_|stored_key())}else{key};
 if key.is_empty(){return Err("Configure your TokenRouter API key in settings.".into())}
 let base=std::env::var("TOKENROUTER_BASE_URL").unwrap_or_else(|_|"https://api.tokenrouter.io/v1".into());
 let client=reqwest::Client::new();
 let url=format!("{}/{}",base.trim_end_matches('/'),endpoint);
 let request=if body.is_empty(){client.get(url)}else{client.post(url).header("Content-Type","application/json").body(body)};
 let response=request.bearer_auth(key).send().await.map_err(|_|"Unable to reach TokenRouter".to_string())?;
 let status=response.status().as_u16();
 if status>=400 {let data=if status==429{r#"{"error":"Rate limit reached. Try again shortly."}"#}else{r#"{"error":"TokenRouter request failed."}"#};channel.send(Part{status:Some(status),chunk:Some(data.as_bytes().to_vec()),done:None,error:None}).map_err(|e|e.to_string())?;}
 else {
 channel.send(Part{status:Some(status),chunk:None,done:None,error:None}).map_err(|e|e.to_string())?;
 let mut stream=response.bytes_stream();
 while let Some(chunk)=stream.next().await {let bytes=chunk.map_err(|e|e.to_string())?;if channel.send(Part{status:None,chunk:Some(bytes.to_vec()),done:None,error:None}).is_err(){return Ok(())}}
 }
 let _=channel.send(Part{status:None,chunk:None,done:Some(true),error:None});Ok(())
}
fn main(){tauri::Builder::default().invoke_handler(tauri::generate_handler![proxy_request,save_api_key]).setup(|app|{
 if let Some(pill)=app.get_webview_window("pill"){if let Some(m)=pill.primary_monitor()?{let width=m.size().width as i32;let pos=m.position();let scale=m.scale_factor();pill.set_position(tauri::PhysicalPosition::new(pos.x+(width-(150.0*scale) as i32)/2,pos.y+(8.0*scale) as i32))?;}}
 Ok(())
 }).run(tauri::generate_context!()).expect("error running AERO AI");}
