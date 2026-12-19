use eframe::egui::{self, Color32, Mesh, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};
use std::f32::consts::TAU;

fn color(r:u8,g:u8,b:u8)->Color32 { Color32::from_rgb(r,g,b) }
fn vertex(mesh:&mut Mesh,p:Pos2,c:Color32) { mesh.colored_vertex(p,c); }
fn quad(mesh:&mut Mesh, points:[Pos2;4], colors:[Color32;4]) {
    let i=mesh.vertices.len() as u32;
    for (p,c) in points.into_iter().zip(colors) { vertex(mesh,p,c); }
    mesh.add_triangle(i,i+1,i+2); mesh.add_triangle(i,i+2,i+3);
}
fn hash(n:u32)->f32 {
    let mut x=n.wrapping_mul(747796405).wrapping_add(2891336453);
    x=((x >> ((x >> 28)+4)) ^ x).wrapping_mul(277803737);
    ((x >> 22)^x) as f32 / u32::MAX as f32
}
pub fn landscape(p:&Painter, rect:Rect, t:f32, animated:bool) {
    let mut m=Mesh::default();
    let sky_top=color(8,15,35); let sky_bottom=color(53,91,150);
    quad(&mut m,[rect.left_top(),rect.right_top(),rect.right_bottom(),rect.left_bottom()],
        [sky_top,sky_top,sky_bottom,sky_bottom]);
    p.add(Shape::Mesh(m.into()));
    let t=if animated { t } else { 0.0 };
    let center=Pos2::new(rect.left()+rect.width()*0.73,rect.top()+rect.height()*0.38);
    let radius=rect.width()*0.45*(1.0+0.025*(t*0.35).sin());
    let mut halo=Mesh::default();
    for i in 0..48 {
        let a=i as f32/48.0*TAU; let b=(i+1) as f32/48.0*TAU;
        let edge=Color32::from_rgba_unmultiplied(96,143,235,0);
        let n=halo.vertices.len() as u32;
        vertex(&mut halo,center,Color32::from_rgba_unmultiplied(96,143,235,90));
        vertex(&mut halo,center+Vec2::angled(a)*radius,edge);
        vertex(&mut halo,center+Vec2::angled(b)*radius,edge);
        halo.add_triangle(n,n+1,n+2);
    }
    p.add(Shape::Mesh(halo.into()));
    for i in 0..115u32 {
        let x=rect.left()+hash(i*7+1)*rect.width();
        let y=rect.top()+hash(i*7+2)*rect.height()*0.69;
        let alpha=(85.0+45.0*(t*0.7+hash(i+900)*TAU).sin()) as u8;
        p.circle_filled(Pos2::new(x,y),0.5+hash(i*7+3)*0.8,Color32::from_rgba_unmultiplied(191,216,255,alpha));
    }
    let tops=[color(54,87,132),color(41,69,113),color(32,54,91),color(23,41,71),color(15,29,53)];
    let bottoms=[color(39,67,108),color(32,53,88),color(25,43,73),color(19,33,57),color(13,24,44)];
    for layer in 0..5usize {
        let base=[0.52,0.62,0.73,0.86,0.98][layer];
        let amp=[0.12,0.13,0.12,0.10,0.08][layer];
        let drift=(t*0.22+layer as f32).sin()*0.004;
        let point=|i:usize| {
            let x=i as f32/160.0;
            let s=(x*19.0+layer as f32*2.1).sin()*0.49
                +(x*43.0+layer as f32*1.7).sin()*0.29
                +(x*91.0+layer as f32*3.1).sin()*0.14
                +(hash(i as u32+layer as u32*600)-0.5)*0.16;
            Pos2::new(rect.left()+x*rect.width(),rect.top()+(base+amp*s+drift)*rect.height())
        };
        let mut mesh=Mesh::default();
        for i in 0..160 {
            let a=point(i); let b=point(i+1);
            quad(&mut mesh,[a,b,Pos2::new(b.x,rect.bottom()),Pos2::new(a.x,rect.bottom())],
                [tops[layer],tops[layer],bottoms[layer],bottoms[layer]]);
            p.line_segment([a,b],Stroke::new(0.9,Color32::from_rgba_unmultiplied(155,192,247,45)));
            if i%11==0 && layer<3 {
                p.add(Shape::convex_polygon(vec![a, a+Vec2::new(12.0,16.0), a+Vec2::new(23.0,43.0)],
                    Color32::from_rgba_unmultiplied(172,203,245,18),Stroke::NONE));
            }
        }
        p.add(Shape::Mesh(mesh.into()));
    }
}
pub fn logo(p:&Painter, rect:Rect) {
    p.rect_filled(rect,rect.width()*0.27,color(67,112,245));
    let inset=rect.shrink(rect.width()*0.07);
    let map=|x:f32,y:f32| Pos2::new(inset.left()+x/256.0*inset.width(),inset.top()+y/256.0*inset.height());
    let capsule=Rect::from_min_max(map(32.0,62.0),map(224.0,194.0));
    p.rect_stroke(capsule,capsule.height()/2.0,Stroke::new(rect.width()*0.028,Color32::WHITE),StrokeKind::Inside);
    let center=map(128.0,128.0);
    let curves=[
        [[128.,79.],[134.,112.],[146.,124.],[179.,128.]],
        [[179.,128.],[146.,132.],[134.,144.],[128.,177.]],
        [[128.,177.],[122.,144.],[110.,132.],[77.,128.]],
        [[77.,128.],[110.,124.],[122.,112.],[128.,79.]],
    ];
    let mut m=Mesh::default();
    for curve in curves {
        for j in 0..12 {
            let eval=|t:f32| {
                let s=1.0-t;
                let calc=|axis:usize| s*s*s*curve[0][axis]+3.0*s*s*t*curve[1][axis]+3.0*s*t*t*curve[2][axis]+t*t*t*curve[3][axis];
                map(calc(0),calc(1))
            };
            let n=m.vertices.len() as u32;
            vertex(&mut m,center,Color32::WHITE);vertex(&mut m,eval(j as f32/12.0),Color32::WHITE);
            vertex(&mut m,eval((j+1) as f32/12.0),Color32::WHITE);m.add_triangle(n,n+1,n+2);
        }
    }
    p.add(Shape::Mesh(m.into()));p.circle_filled(map(184.,88.),rect.width()*0.027,Color32::WHITE);
}
pub fn wave(p:&Painter,center:Pos2,t:f32,active:bool) {
    for i in 0..5 {
        let h=if active { 5.0+14.0*((t*8.0+i as f32*0.8).sin().abs()) } else { 4.0+(i%3) as f32*2.0 };
        let c=Pos2::new(center.x+(i as f32-2.0)*4.0,center.y);
        p.rect_filled(Rect::from_center_size(c,Vec2::new(2.3,h)),2.0,color(151,209,255));
    }
}
