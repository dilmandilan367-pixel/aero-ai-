use crate::provider::Event;
use std::sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}, mpsc::Sender};
use std::process::Child;

pub struct Speech {
    cancel: Arc<AtomicBool>,
    child: Arc<Mutex<Option<Child>>>,
}
impl Default for Speech {
    fn default() -> Self {
        Self { cancel: Arc::new(AtomicBool::new(false)), child: Arc::new(Mutex::new(None)) }
    }
}
impl Speech {
    pub fn stop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
        if let Ok(mut slot) = self.child.lock() {
            if let Some(child) = slot.as_mut() { let _ = child.kill(); let _ = child.wait(); }
            *slot = None;
        }
    }
    pub fn start(&mut self, listen: bool, text: String, voice: String, rate: i32, id: u64, tx: Sender<Event>) {
        self.stop();
        self.cancel = Arc::new(AtomicBool::new(false));
        let cancel = self.cancel.clone();
        let slot = self.child.clone();
        std::thread::spawn(move || {
            let result = run(listen, text, voice, rate, cancel.clone(), slot);
            if !cancel.load(Ordering::Relaxed) { let _ = tx.send(Event::Speech(id, result)); }
        });
    }
}
#[cfg(windows)]
fn run(listen: bool, text: String, voice: String, rate: i32,
    cancel: Arc<AtomicBool>, slot: Arc<Mutex<Option<Child>>>) -> Result<String, String> {
    use std::io::{Read, Write};
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    let script = if listen {
        r#"[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false); $ErrorActionPreference='Stop'; Add-Type -AssemblyName System.Speech; $r=[System.Speech.Recognition.SpeechRecognitionEngine]::new(); $r.LoadGrammar([System.Speech.Recognition.DictationGrammar]::new()); $r.SetInputToDefaultAudioDevice(); $v=$r.Recognize([TimeSpan]::FromSeconds(12)); if($v){[Console]::Write($v.Text)}; $r.Dispose()"#
    } else {
        r#"[Console]::InputEncoding=[Text.UTF8Encoding]::new($false); $ErrorActionPreference='Stop'; Add-Type -AssemblyName System.Speech; $p=[Console]::In.ReadToEnd()|ConvertFrom-Json; $s=[System.Speech.Synthesis.SpeechSynthesizer]::new(); if($p.voice){$s.SelectVoice([string]$p.voice)}; $s.Rate=[int]$p.rate; $s.Speak([string]$p.text); $s.Dispose()"#
    };
    let mut child = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .creation_flags(0x08000000).stdin(Stdio::piped()).stdout(Stdio::piped())
        .stderr(Stdio::null()).spawn().map_err(|_| "Windows speech is unavailable.".to_string())?;
    if !listen {
        let data = serde_json::json!({"text":text,"voice":voice,"rate":rate.clamp(-10,10)}).to_string();
        if let Some(mut stdin) = child.stdin.take() { let _ = stdin.write_all(data.as_bytes()); }
    }
    let mut stdout = child.stdout.take().ok_or("Speech output unavailable")?;
    {
        let mut guard = slot.lock().map_err(|_| "Speech process unavailable")?;
        if cancel.load(Ordering::Relaxed) { let _ = child.kill(); let _ = child.wait(); return Ok(String::new()); }
        *guard = Some(child);
    }
    let mut output = String::new();
    let _ = stdout.read_to_string(&mut output);
    let mut guard = slot.lock().map_err(|_| "Speech process unavailable")?;
    let status = guard.take().and_then(|mut p| p.wait().ok());
    if status.map(|s| !s.success()).unwrap_or(true) { return Err("Windows speech failed. Check the installed speech language and microphone settings.".into()); }
    if listen && output.trim().is_empty() { return Err("No speech was recognized.".into()); }
    Ok(output.trim().into())
}
#[cfg(not(windows))]
fn run(_: bool, _: String, _: String, _: i32, _: Arc<AtomicBool>, _: Arc<Mutex<Option<Child>>>) -> Result<String, String> {
    Err("Native speech is currently available on Windows.".into())
}
