use std::sync::LazyLock;

use egui::{
    Context, FontData, FontFamily, FontId, Ui,
    epaint::text::{FontInsert, FontPriority, InsertFontFamily},
};

pub(crate) const BODY_SIZE: f32 = 14.0;
pub(crate) const TITLE_SIZE: f32 = 16.0;
static MEDIUM_FAMILY: LazyLock<FontFamily> =
    LazyLock::new(|| FontFamily::Name("shadcn-egui-kit/Geist Medium".into()));

pub(super) fn install(ctx: &Context) {
    ctx.add_font(FontInsert::new(
        "Geist",
        FontData::from_static(include_bytes!("../../assets/Geist-Regular.ttf")),
        vec![
            InsertFontFamily {
                family: FontFamily::Proportional,
                priority: FontPriority::Highest,
            },
            InsertFontFamily {
                family: MEDIUM_FAMILY.clone(),
                priority: FontPriority::Lowest,
            },
        ],
    ));
    ctx.add_font(FontInsert::new(
        "Geist Medium",
        FontData::from_static(include_bytes!("../../assets/Geist-Medium.ttf")),
        vec![InsertFontFamily {
            family: MEDIUM_FAMILY.clone(),
            priority: FontPriority::Highest,
        }],
    ));
}

pub(crate) fn medium_font(ui: &Ui, size: f32) -> FontId {
    // Consumers can render individual widgets with their own egui fonts.
    let family = ui.fonts(|fonts| fonts.families().contains(&MEDIUM_FAMILY));
    FontId::new(
        size,
        if family {
            MEDIUM_FAMILY.clone()
        } else {
            FontFamily::Proportional
        },
    )
}
