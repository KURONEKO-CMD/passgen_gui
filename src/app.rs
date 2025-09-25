use eframe::egui::{self, FontData, FontDefinitions, FontFamily};
use passgen::generate_password; // 调用你写的库函数

pub struct PassgenApp {
    length: usize,
    use_uppercase: bool,
    use_lowercase: bool,
    use_number: bool,
    use_symbols: bool,
    result: String,
}

impl PassgenApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_custom_fonts(&cc.egui_ctx);

        Self {
            length: 12,
            use_uppercase: true,
            use_lowercase: true,
            use_number: true,
            use_symbols: false,
            result: String::new(),
        }
    }
}

impl eframe::App for PassgenApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {

            ui.with_layout(egui::Layout::top_down(egui::Align::Center),|ui|{
            
            let form_w = 240.0;
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);

            
            ui.set_width(form_w);

            ui.heading("密码生成器 (PassGen)");
            ui.separator();

            ui.add_sized([form_w, 0.0], egui::Slider::new(&mut self.length, 4..=64).text("长度"));


            ui.checkbox(&mut self.use_uppercase, "大写字母 (A-Z)");
            ui.checkbox(&mut self.use_lowercase, "小写字母 (a-z)");
            ui.checkbox(&mut self.use_number, "数字 (0-9)");
            ui.checkbox(&mut self.use_symbols, "符号 (!@#$)");

            if ui.button("生成密码").clicked() {
                if self.use_uppercase || self.use_lowercase || self.use_number || self.use_symbols {
                    self.result = generate_password(
                        self.length,
                        self.use_uppercase,
                        self.use_lowercase,
                        self.use_number,
                        self.use_symbols,
                    );
                } else {
                    self.result = "⚠️ 请选择至少一种字符类型".to_string();
                }
            }

            ui.separator();
            ui.label("生成结果：");
            ui.text_edit_singleline(&mut self.result);

            if ui.button("复制到剪贴板").clicked(){
                ctx.copy_text(self.result.clone());
            }
        });
    });
}
}
/// 字体设置（支持中文）
fn setup_custom_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    fonts.font_data.insert(
        "noto_cn".to_owned(),
        FontData::from_static(include_bytes!("../assets/NotoSansSC-Regular.ttf")).into(),
    );

    fonts
        .families
        .get_mut(&FontFamily::Proportional)
        .unwrap()
        .insert(0, "noto_cn".to_owned());
    fonts
        .families
        .get_mut(&FontFamily::Monospace)
        .unwrap()
        .insert(0, "noto_cn".to_owned());

    ctx.set_fonts(fonts);
}
