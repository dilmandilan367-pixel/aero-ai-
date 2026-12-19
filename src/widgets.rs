use eframe::egui::{self, Color32, FontId, RichText, Stroke, Ui};
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

pub const TEXT:Color32=Color32::from_rgb(241,246,255);
pub const MUTED:Color32=Color32::from_rgb(177,195,224);
pub const ACCENT:Color32=Color32::from_rgb(142,199,255);
pub const PANEL:Color32=Color32::from_rgb(24,42,73);
pub const BORDER:Color32=Color32::from_rgb(64,87,124);
pub fn panel() -> egui::Frame {
    egui::Frame::NONE.fill(PANEL).stroke(Stroke::new(1.0,BORDER)).corner_radius(18_u8).inner_margin(16)
}
pub fn button(ui:&mut Ui, text:&str, primary:bool) -> egui::Response {
    let fill=if primary { Color32::from_rgb(65,105,235) } else { Color32::from_rgb(37,58,94) };
    ui.add(egui::Button::new(RichText::new(text).color(TEXT).size(14.0))
        .fill(fill).stroke(Stroke::new(1.0,if primary { ACCENT } else { BORDER })).corner_radius(12_u8))
}
pub fn title(ui:&mut Ui,text:&str) {
    ui.label(RichText::new(text).size(26.0).strong().color(TEXT));
}
pub fn note(ui:&mut Ui,text:&str) {
    ui.label(RichText::new(text).size(13.0).color(MUTED));
}
fn flush(ui:&mut Ui, job:&mut egui::text::LayoutJob) {
    if job.text.is_empty() { return; }
    job.wrap.max_width=ui.available_width().max(40.0);
    ui.add(egui::Label::new(std::mem::take(job)));
    ui.add_space(4.0);
}
pub fn markdown(ui:&mut Ui, source:&str) {
    let mut job=egui::text::LayoutJob::default();
    let mut heading=0u8; let mut code=false; let mut strong=false; let mut emphasis=false;
    for event in Parser::new_ext(source,Options::all()) {
        match event {
            Event::Start(Tag::Heading{level,..})=>{flush(ui,&mut job);heading=level as u8;},
            Event::End(TagEnd::Heading(_))=>{flush(ui,&mut job);heading=0;},
            Event::Start(Tag::CodeBlock(_))=>{flush(ui,&mut job);code=true;},
            Event::End(TagEnd::CodeBlock)=>{flush(ui,&mut job);code=false;},
            Event::Start(Tag::Strong)=>strong=true, Event::End(TagEnd::Strong)=>strong=false,
            Event::Start(Tag::Emphasis)=>emphasis=true, Event::End(TagEnd::Emphasis)=>emphasis=false,
            Event::Start(Tag::Item)=>{flush(ui,&mut job);job.append("•  ",0.0,egui::TextFormat::default());},
            Event::End(TagEnd::Item)|Event::End(TagEnd::Paragraph)=>flush(ui,&mut job),
            Event::SoftBreak=>job.append(" ",0.0,egui::TextFormat::default()),
            Event::HardBreak=>job.append("\n",0.0,egui::TextFormat::default()),
            Event::Text(s)|Event::Code(s)=>{
                let size=if heading>0 { 24.0-heading as f32*1.6 } else { 15.0 };
                let format=egui::TextFormat {
                    font_id:if code { FontId::monospace(13.0) } else { FontId::proportional(size) },
                    color:if code { ACCENT } else { TEXT },
                    italics:emphasis,
                    background:if code { Color32::from_rgb(12,26,49) } else { Color32::TRANSPARENT },
                    ..Default::default()
                };
                if strong { job.append(&s,0.0,egui::TextFormat { color:Color32::WHITE, ..format }); }
                else { job.append(&s,0.0,format); }
            }
            Event::Start(Tag::TableCell)=>{job.append("  |  ",0.0,egui::TextFormat::default());},
            Event::End(TagEnd::TableRow)|Event::End(TagEnd::TableHead)=>flush(ui,&mut job),
            _=>{}
        }
    }
    flush(ui,&mut job);
}
