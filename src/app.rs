use crate::{artwork, provider::{self, Event}, speech::Speech, storage::{self, Chat, Message, Settings}, widgets as w};
use base64::Engine;
use eframe::egui::{self, Align, Color32, Layout, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2, ViewportCommand};
use global_hotkey::{hotkey::{Code, HotKey, Modifiers}, GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use std::{sync::{Arc, atomic::{AtomicBool, Ordering}, mpsc::{self, Receiver, Sender}}, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

#[derive(Clone, Copy, PartialEq)]
enum Page { Chat, History, Settings }
struct Attachment { name:String, text:String, image:Option<String> }
pub struct AeroApp {
    data: Settings, key:String, key_entry:String, models:Vec<String>, input:String,
    active:Option<u64>, page:Page, tab:usize, setup:bool, open:bool, window_open:bool, positioned:bool,
    runtime:tokio::runtime::Runtime, tx:Sender<Event>, rx:Receiver<Event>,
    pending:Option<(u64,u64)>, cancel:Arc<AtomicBool>, discovering:bool,
    speech:Speech, speech_id:u64, listening:bool, speaking:bool,
    hotkeys:Option<GlobalHotKeyManager>, open_key:u32, voice_key:u32,
    notice:String, dirty:bool, last_save:Instant, attachment:Option<Attachment>,
    editing:Option<usize>, rename:Option<(u64,String)>,
}
fn id() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos() as u64
}
impl AeroApp {
    pub fn new(cc:&eframe::CreationContext<'_>) -> Self {
        let data=storage::load(); let setup=!data.setup_complete;
        let (tx,rx)=mpsc::channel();
        let open_key=HotKey::new(Some(Modifiers::CONTROL),Code::Space);
        let voice_key=HotKey::new(Some(Modifiers::ALT),Code::KeyV);
        let open_id=open_key.id();let voice_id=voice_key.id();
        let hotkeys=GlobalHotKeyManager::new().ok().and_then(|manager| {
            if manager.register(open_key).is_ok() {
                let _=manager.register(voice_key); Some(manager)
            } else { None }
        });
        let mut visuals=egui::Visuals::dark();
        visuals.window_fill=w::PANEL; visuals.panel_fill=Color32::TRANSPARENT;
        visuals.widgets.inactive.bg_fill=Color32::from_rgb(35,55,91);
        visuals.widgets.hovered.bg_fill=Color32::from_rgb(53,80,127);
        visuals.selection.bg_fill=Color32::from_rgb(60,98,213);
        cc.egui_ctx.set_visuals(visuals);
        let mut style=(*cc.egui_ctx.style()).clone();
        style.spacing.item_spacing=Vec2::new(8.0,8.0);
        style.spacing.button_padding=Vec2::new(12.0,7.0);
        cc.egui_ctx.set_style(style);
        Self { data, key:storage::get_key(), key_entry:String::new(), models:Vec::new(), input:String::new(),
            active:None,page:if setup {Page::Settings} else {Page::Chat},tab:0,setup,open:setup,window_open:setup,positioned:false,
            runtime:tokio::runtime::Runtime::new().expect("native async runtime"),tx,rx,pending:None,
            cancel:Arc::new(AtomicBool::new(false)),discovering:false,speech:Speech::default(),speech_id:0,
            listening:false,speaking:false,hotkeys,open_key:open_id,voice_key:voice_id,
            notice:String::new(),dirty:false,last_save:Instant::now(),attachment:None,editing:None,rename:None }
    }
    fn resize(&mut self, ctx:&egui::Context, expanded:bool) {
        let size=if expanded {Vec2::new(740.0,570.0)} else {Vec2::new(160.0,52.0)};
        let outer=ctx.input(|i| i.viewport().outer_rect);
        let monitor=ctx.input(|i| i.viewport().monitor_size);
        let center=outer.map(|r|r.center().x).unwrap_or_else(||monitor.map(|s|s.x/2.0).unwrap_or(450.0));
        let mut x=center-size.x/2.0;
        if let Some(m)=monitor { x=x.max(0.0).min((m.x-size.x).max(0.0)); }
        let y=outer.map(|r|r.top()).unwrap_or(8.0).max(0.0);
        ctx.send_viewport_cmd(ViewportCommand::InnerSize(size));
        ctx.send_viewport_cmd(ViewportCommand::OuterPosition(Pos2::new(x,y)));
        self.window_open=expanded;
    }
    fn show(&mut self,ctx:&egui::Context) {
        self.open=true;
        if !self.window_open { self.resize(ctx,true); }
        ctx.request_repaint();
    }
    fn close_panel(&mut self) { self.open=false; self.speech.stop(); self.listening=false; self.speaking=false; self.speech_id+=1; }
    fn auth(&self)->String { if self.key_entry.trim().is_empty() { self.key.clone() } else { self.key_entry.trim().to_owned() } }
    fn discover(&mut self) {
        if self.discovering { return; }
        self.discovering=true; self.notice.clear();
        let base=self.data.base_url.clone();let key=self.auth();let tx=self.tx.clone();
        self.runtime.spawn(async move { let _=tx.send(Event::Models(provider::models(base,key).await)); });
    }
    fn save_settings(&mut self) {
        if !self.key_entry.trim().is_empty() {
            match storage::save_key(self.key_entry.trim()) {
                Ok(())=>{self.key=self.key_entry.trim().to_owned();self.key_entry.clear();},
                Err(e)=>{self.notice=e;return;}
            }
        }
        if self.setup && (self.key.is_empty() || self.data.model.trim().is_empty()) {
            self.notice="Enter an API key and choose a model to finish setup.".into();return;
        }
        self.data.setup_complete=true;self.setup=false;self.dirty=true;self.persist();
        self.page=Page::Chat;self.notice.clear();
    }
    fn persist(&mut self) {
        if self.dirty {
            match storage::save(&self.data) { Ok(())=>self.dirty=false,Err(e)=>self.notice=format!("Could not save workspace: {e}") }
            self.last_save=Instant::now();
        }
    }
    fn stop(&mut self) {
        self.cancel.store(true,Ordering::Relaxed);
        self.pending=None;self.dirty=true;
    }
    fn new_chat(&mut self) {
        if self.pending.is_some() { self.stop(); }
        self.active=None;self.input.clear();self.editing=None;self.attachment=None;self.page=Page::Chat;
    }
    fn send(&mut self) {
        if self.pending.is_some() || self.input.trim().is_empty() {return;}
        if self.auth().is_empty() || self.data.model.trim().is_empty() {
            self.page=Page::Settings;self.tab=0;self.notice="Connect an API key and select a model first.".into();return;
        }
        let mut content=self.input.trim().to_owned(); let mut image=None;
        if let Some(a)=self.attachment.take() {
            if !a.text.is_empty() {content.push_str(&format!("\n\nFile: {}\n{}",a.name,a.text));}
            image=a.image;
        }
        let chat_id=if let Some(active)=self.active { active } else {
            let chat_id=id();
            self.data.chats.insert(0,Chat { id:chat_id,title:content.chars().take(42).collect(),..Default::default() });
            self.active=Some(chat_id);chat_id
        };
        if let Some(chat)=self.data.chats.iter_mut().find(|c|c.id==chat_id) {
            if let Some(index)=self.editing.take() { chat.messages.truncate(index); }
            chat.messages.push(Message {role:"user".into(),content,model:String::new(),image});
        }
        self.input.clear();self.page=Page::Chat;self.start_request(chat_id);
    }
    fn start_request(&mut self,chat_id:u64) {
        let Some(chat)=self.data.chats.iter_mut().find(|c|c.id==chat_id) else {return;};
        let messages=chat.messages.clone();let request=id();
        chat.messages.push(Message {role:"assistant".into(),model:self.data.model.clone(),..Default::default()});
        self.cancel=Arc::new(AtomicBool::new(false));let cancel=self.cancel.clone();
        self.pending=Some((request,chat_id));self.dirty=true;self.notice.clear();
        let base=self.data.base_url.clone();let key=self.auth();let model=self.data.model.clone();
        let prompt=self.data.prompt.clone();let temp=self.data.temperature;let tx=self.tx.clone();
        self.runtime.spawn(async move {
            let result=provider::chat(base,key,model,prompt,temp,messages,request,tx.clone(),cancel).await;
            let _=tx.send(Event::Finished(request,result));
        });
    }
    fn regenerate(&mut self,index:usize) {
        if self.pending.is_some() {return;}
        let Some(cid)=self.active else {return;};
        if let Some(chat)=self.data.chats.iter_mut().find(|c|c.id==cid) {
            chat.messages.truncate(index);
            if chat.messages.last().map(|m|m.role.as_str())!=Some("user") {return;}
            self.start_request(cid);
        }
    }
    fn speech_start(&mut self, listen:bool, text:String) {
        self.speech_id+=1;self.listening=listen;self.speaking=!listen;
        self.speech.start(listen,text,self.data.voice.clone(),self.data.speech_rate,self.speech_id,self.tx.clone());
    }
    fn stop_speech(&mut self) {self.speech_id+=1;self.speech.stop();self.listening=false;self.speaking=false;}
    fn events(&mut self) {
        while let Ok(event)=self.rx.try_recv() {
            match event {
                Event::Models(result)=>{
                    self.discovering=false;
                    match result { Ok(models)=>{self.models=models;if self.data.model.is_empty(){self.data.model=self.models[0].clone();self.dirty=true;}self.notice="Models loaded.".into();},Err(e)=>self.notice=e }
                }
                Event::Delta(request,delta)=>{
                    if let Some((r,cid))=self.pending {
                        if r==request {
                            if let Some(m)=self.data.chats.iter_mut().find(|c|c.id==cid).and_then(|c|c.messages.last_mut()) {m.content.push_str(&delta);self.dirty=true;}
                        }
                    }
                }
                Event::Finished(request,result)=>{
                    if let Some((r,cid))=self.pending {
                        if r==request {
                            self.pending=None;self.dirty=true;
                            if let Err(e)=result {self.notice=e;}
                            else if self.data.speak {
                                let text=self.data.chats.iter().find(|c|c.id==cid).and_then(|c|c.messages.last()).map(|m|m.content.clone()).unwrap_or_default();
                                if !text.is_empty() {self.speech_start(false,text);}
                            }
                        }
                    }
                }
                Event::Speech(sid,result)=>{
                    if sid==self.speech_id {
                        let was_listening=self.listening;self.listening=false;self.speaking=false;
                        match result {Ok(text)=>{if was_listening {if !self.input.is_empty(){self.input.push(' ');}self.input.push_str(&text);self.page=Page::Chat;}},Err(e)=>self.notice=e}
                    }
                }
            }
        }
    }
    fn attach(&mut self) {
        if let Some(p)=rfd::FileDialog::new().set_title("Attach a file").pick_file() {
            let name=p.file_name().unwrap_or_default().to_string_lossy().to_string();
            match std::fs::read(&p) {
                Ok(b) if b.len()<=8_000_000=>{
                    let ext=p.extension().and_then(|x|x.to_str()).unwrap_or("").to_ascii_lowercase();
                    let mime=match ext.as_str() {"png"=>Some("image/png"),"jpg"|"jpeg"=>Some("image/jpeg"),"webp"=>Some("image/webp"),"gif"=>Some("image/gif"),_=>None};
                    if let Some(mime)=mime {
                        let image=format!("data:{mime};base64,{}",base64::engine::general_purpose::STANDARD.encode(b));
                        self.attachment=Some(Attachment{name,text:String::new(),image:Some(image)});
                    } else if let Ok(text)=String::from_utf8(b) {self.attachment=Some(Attachment{name,text,image:None});}
                    else {self.notice="Choose an image or UTF-8 text file.".into();}
                }
                Ok(_)=>self.notice="Files must be under 8 MB.".into(),
                Err(e)=>self.notice=e.to_string(),
            }
        }
    }
    fn export(&mut self) {
        let Some(chat)=self.data.chats.iter().find(|c|Some(c.id)==self.active) else {return;};
        if let Some(path)=rfd::FileDialog::new().set_file_name("aero-conversation.md").save_file() {
            let text=chat.messages.iter().map(|m|format!("## {}\n\n{}",m.role,m.content)).collect::<Vec<_>>().join("\n\n");
            if let Err(e)=std::fs::write(path,text) {self.notice=e.to_string();}
        }
    }
    fn pill(&mut self,ui:&mut egui::Ui,ctx:&egui::Context,t:f32) {
        let rect=ui.max_rect();let p=ui.painter();
        let pill=rect.shrink(5.0);
        p.rect_filled(pill,24_u8,Color32::from_rgb(25,42,75));
        p.rect_stroke(pill,24_u8,Stroke::new(1.0,w::BORDER),StrokeKind::Inside);
        artwork::logo(p,Rect::from_min_size(pill.min+Vec2::new(5.0,5.0),Vec2::splat(32.0)));
        p.text(Pos2::new(pill.left()+45.0,pill.center().y),egui::Align2::LEFT_CENTER,"AERO",egui::FontId::proportional(13.0),w::TEXT);
        artwork::wave(p,Pos2::new(pill.right()-19.0,pill.center().y),t,self.pending.is_some()||self.listening||self.speaking);
        let response=ui.allocate_rect(rect,Sense::click_and_drag());
        if response.clicked() {self.show(ctx);}
        if response.drag_started() {ctx.send_viewport_cmd(ViewportCommand::StartDrag);}
        response.context_menu(|ui| {
            if ui.button("Open AERO").clicked(){self.page=Page::Chat;self.show(ctx);ui.close_menu();}
            if ui.button("Settings").clicked(){self.page=Page::Settings;self.show(ctx);ui.close_menu();}
            if ui.button("Quit AERO").clicked(){self.persist();ctx.send_viewport_cmd(ViewportCommand::Close);}
        });
    }
    fn header(&mut self,ui:&mut egui::Ui,_ctx:&egui::Context) {
        ui.horizontal(|ui| {
            let (r,_) = ui.allocate_exact_size(Vec2::splat(32.0),Sense::hover());artwork::logo(ui.painter(),r);
            ui.label(egui::RichText::new("AERO AI").size(17.0).strong().color(w::TEXT));
            ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                if w::button(ui,"×",false).clicked(){self.close_panel();}
                if w::button(ui,"Settings",self.page==Page::Settings).clicked(){self.page=Page::Settings;self.tab=0;}
                if w::button(ui,"History",self.page==Page::History).clicked(){self.page=Page::History;}
                if w::button(ui,"New",false).clicked(){self.new_chat();}
            });
        });
        ui.add_space(4.0);
    }
    fn history(&mut self,ui:&mut egui::Ui) {
        w::title(ui,"Conversations");
        egui::ScrollArea::vertical().show(ui,|ui| {
            let mut action=None;
            for c in &self.data.chats {
                w::panel().show(ui,|ui|{ui.horizontal(|ui|{
                    if w::button(ui,&c.title,false).clicked(){action=Some((0,c.id));}
                    if ui.small_button(if c.pinned {"Unpin"} else {"Pin"}).clicked(){action=Some((1,c.id));}
                    if ui.small_button("Rename").clicked(){action=Some((2,c.id));}
                    if ui.small_button("Delete").clicked(){action=Some((3,c.id));}
                });});
            }
            if let Some((kind,cid))=action {
                match kind {
                    0=>{self.active=Some(cid);self.page=Page::Chat;},
                    1=>{if let Some(c)=self.data.chats.iter_mut().find(|c|c.id==cid){c.pinned=!c.pinned;self.dirty=true;}},
                    2=>{if let Some(c)=self.data.chats.iter().find(|c|c.id==cid){self.rename=Some((cid,c.title.clone()));}},
                    3=>{if self.pending.is_none(){self.data.chats.retain(|c|c.id!=cid);if self.active==Some(cid){self.active=None;}self.dirty=true;}},
                    _=>{}
                }
            }
        });
        if let Some((cid,mut name))=self.rename.take() {
            ui.horizontal(|ui|{ui.text_edit_singleline(&mut name);if w::button(ui,"Save name",true).clicked(){
                if !name.trim().is_empty(){if let Some(c)=self.data.chats.iter_mut().find(|c|c.id==cid){c.title=name.trim().into();self.dirty=true;}}name.clear();
            }});
            if !name.is_empty(){self.rename=Some((cid,name));}
        }
    }
    fn settings(&mut self,ui:&mut egui::Ui) {
        w::title(ui,if self.setup {"Set up AERO AI"} else {"AERO settings"});
        ui.horizontal(|ui|{for (i,label) in ["Connection","Voice","Appearance"].iter().enumerate(){
            if w::button(ui,label,self.tab==i).clicked(){self.tab=i;}
        }});
        egui::ScrollArea::vertical().max_height(350.0).show(ui,|ui|{
            match self.tab {
                0=>{
                    w::note(ui,"Connect a TokenRouter account or an OpenAI-compatible server.");
                    ui.label("API base URL");ui.text_edit_singleline(&mut self.data.base_url);
                    ui.label("API key");
                    ui.add(egui::TextEdit::singleline(&mut self.key_entry).password(true).hint_text(if self.key.is_empty() {"Enter API key"} else {"Key saved securely"}));
                    w::note(ui,"Keys are stored in Windows Credential Manager.");
                    ui.horizontal(|ui|{
                        ui.label("Model");
                        if w::button(ui,if self.discovering {"Loading…"} else {"Discover models"},false).clicked(){self.discover();}
                    });
                    ui.text_edit_singleline(&mut self.data.model);
                    if !self.models.is_empty() {
                        egui::ComboBox::from_id_salt("models").selected_text(&self.data.model).show_ui(ui,|ui|{
                            for m in &self.models {ui.selectable_value(&mut self.data.model,m.clone(),m);}
                        });
                    }
                    ui.label("System prompt");ui.add(egui::TextEdit::multiline(&mut self.data.prompt).desired_rows(2));
                    ui.add(egui::Slider::new(&mut self.data.temperature,0.0..=2.0).text("Temperature"));
                }
                1=>{
                    ui.checkbox(&mut self.data.speak,"Speak responses");
                    w::note(ui,"Voice input uses the installed Windows speech recognizer when you press Listen.");
                    ui.label("Windows voice name (optional)");ui.text_edit_singleline(&mut self.data.voice);
                    ui.add(egui::Slider::new(&mut self.data.speech_rate,-10..=10).text("Speech rate"));
                    if self.speaking||self.listening {if w::button(ui,"Stop speech",false).clicked(){self.stop_speech();}}
                }
                _=>{
                    if ui.checkbox(&mut self.data.reduced_motion,"Reduce motion").changed(){self.dirty=true;}
                    w::note(ui,"Ctrl + Space opens or collapses AERO. Alt + V starts voice input.");
                    if self.hotkeys.is_none(){w::note(ui,"Global shortcut unavailable. Click the floating pill to open AERO.");}
                    if w::button(ui,"Quit AERO",false).clicked(){self.persist();ui.ctx().send_viewport_cmd(ViewportCommand::Close);}
                }
            }
        });
        ui.horizontal(|ui|{
            if w::button(ui,if self.setup {"Finish setup"} else {"Save settings"},true).clicked(){self.save_settings();}
            if !self.setup && w::button(ui,"Back to chat",false).clicked(){self.page=Page::Chat;}
        });
    }
    fn chat(&mut self,ui:&mut egui::Ui) {
        let messages=self.data.chats.iter().find(|c|Some(c.id)==self.active).map(|c|c.messages.clone()).unwrap_or_default();
        let mut action=None;
        let height=(ui.available_height()-135.0).max(70.0);
        egui::ScrollArea::vertical().id_salt("chat-scroll").max_height(height).stick_to_bottom(true).show(ui,|ui|{
            if messages.is_empty() {
                ui.add_space(32.0);
                ui.vertical_centered(|ui|{
                    let (r,_) = ui.allocate_exact_size(Vec2::splat(58.0),Sense::hover());artwork::logo(ui.painter(),r);
                    w::title(ui,"Your AI, within reach.");
                    w::note(ui,"Ask a question to start a conversation.");
                });
                ui.add_space(18.0);
                ui.horizontal_wrapped(|ui|{
                    for text in ["Explore an idea","Write a draft","Explain code","Plan my week"] {
                        if w::button(ui,text,false).clicked(){self.input=text.into();}
                    }
                });
            }
            for (i,m) in messages.iter().enumerate() {
                w::panel().show(ui,|ui|{
                    ui.horizontal(|ui|{
                        ui.label(egui::RichText::new(if m.role=="assistant" {"AERO"} else {"You"}).strong().color(w::ACCENT));
                        if !m.model.is_empty(){w::note(ui,&m.model);}
                    });
                    if !m.content.is_empty(){w::markdown(ui,&m.content);} else if self.pending.is_some(){w::note(ui,"Generating…");}
                    if m.image.is_some(){w::note(ui,"Image attached");}
                    ui.horizontal(|ui|{
                        if ui.small_button("Copy").clicked(){ui.ctx().copy_text(m.content.clone());}
                        if self.pending.is_none() {
                            if m.role=="assistant" && ui.small_button("Regenerate").clicked(){action=Some((0,i));}
                            if m.role=="user" && ui.small_button("Edit").clicked(){action=Some((1,i));}
                        }
                    });
                });
                ui.add_space(5.0);
            }
        });
        if let Some((kind,i))=action {
            if kind==0 {self.regenerate(i);}
            else if let Some(m)=messages.get(i){self.input=m.content.clone();self.editing=Some(i);}
        }
        if let Some(name)=self.attachment.as_ref().map(|a|a.name.clone()) {
            ui.horizontal(|ui|{w::note(ui,&name);if ui.small_button("Remove").clicked(){self.attachment=None;}});
        }
        w::panel().show(ui,|ui|{
            ui.add(egui::TextEdit::multiline(&mut self.input).hint_text("Ask AERO…").desired_rows(2).desired_width(f32::INFINITY));
            ui.horizontal(|ui|{
                if w::button(ui,"Attach",false).clicked(){self.attach();}
                if w::button(ui,if self.listening {"Stop listening"} else {"Voice"},false).clicked(){
                    if self.listening {self.stop_speech();}else{self.speech_start(true,String::new());}
                }
                if self.speaking && w::button(ui,"Stop speech",false).clicked(){self.stop_speech();}
                if self.active.is_some() && w::button(ui,"Export",false).clicked(){self.export();}
                ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                    if self.pending.is_some() {
                        if w::button(ui,"Stop",true).clicked(){self.stop();}
                    } else if w::button(ui,if self.editing.is_some() {"Send edit"} else {"Send"},true).clicked(){self.send();}
                });
            });
        });
    }
}
impl eframe::App for AeroApp {
    fn clear_color(&self,_:&egui::Visuals)->[f32;4] {[0.0,0.0,0.0,0.0]}
    fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame) {
        self.events();
        while let Ok(event)=GlobalHotKeyEvent::receiver().try_recv() {
            if event.state!=HotKeyState::Pressed {continue;}
            if event.id==self.open_key {
                if self.open {self.close_panel();}else{self.show(ctx);}
            } else if event.id==self.voice_key {
                self.show(ctx);self.page=Page::Chat;
                if self.listening {self.stop_speech();}else{self.speech_start(true,String::new());}
            }
        }
        if !self.positioned {
            let size=if self.window_open {740.0} else {160.0};
            if let Some(m)=ctx.input(|i|i.viewport().monitor_size) {
                ctx.send_viewport_cmd(ViewportCommand::OuterPosition(Pos2::new(((m.x-size)/2.0).max(0.0),8.0)));
                self.positioned=true;
            }
        }
        if ctx.input(|i|i.key_pressed(egui::Key::Escape)) && self.open {self.close_panel();}
        if ctx.input(|i|i.modifiers.ctrl && i.key_pressed(egui::Key::Enter)) && self.page==Page::Chat {self.send();}
        let anim=ctx.animate_bool_with_time(egui::Id::new("expand"),self.open,if self.data.reduced_motion {0.01} else {0.28});
        if !self.open && self.window_open && anim<0.02 {self.resize(ctx,false);}
        let t=ctx.input(|i|i.time) as f32;
        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ctx,|ui|{
            if !self.window_open {self.pill(ui,ctx,t);return;}
            let rect=ui.max_rect();
            artwork::landscape(ui.painter(),rect,t,!self.data.reduced_motion);
            ui.add_space(10.0);
            ui.horizontal(|ui|{ui.add_space(14.0);self.header(ui,ctx);});
            ui.add_space((1.0-anim)*8.0);
            ui.scope(|ui|{
                ui.set_min_width((rect.width()-32.0).max(100.0));
                ui.add_space(5.0);
                match self.page {Page::Chat=>self.chat(ui),Page::History=>self.history(ui),Page::Settings=>self.settings(ui)}
                if !self.notice.is_empty() {
                    ui.horizontal(|ui|{w::note(ui,&self.notice);if ui.small_button("Dismiss").clicked(){self.notice.clear();}});
                }
            });
        });
        if self.dirty && (self.pending.is_none() || self.last_save.elapsed()>Duration::from_secs(2)) {self.persist();}
        if ctx.input(|i|i.viewport().close_requested()) {self.persist();self.speech.stop();}
        ctx.request_repaint_after(if self.data.reduced_motion && self.pending.is_none() && !self.listening {
            Duration::from_millis(250)
        } else {Duration::from_millis(33)});
    }
}
