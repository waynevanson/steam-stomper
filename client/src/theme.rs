use bevy::{
    prelude::*,
    text::{Font, FontSource},
};

pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::srgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
}

pub const PAPER: Color = rgb(242, 232, 207);
pub const PAPER_LIGHT: Color = rgb(251, 246, 230);
pub const INK: Color = rgb(27, 23, 20);
pub const INK_SOFT: Color = rgb(74, 65, 54);
pub const SHADOW: Color = rgb(189, 174, 144);
pub const RUST: Color = rgb(183, 65, 14);
pub const RUST_DARK: Color = rgb(122, 42, 12);
pub const MUSTARD: Color = rgb(217, 164, 65);
pub const GOLD: Color = rgb(230, 183, 96);
pub const TEAL: Color = rgb(63, 111, 106);
pub const SKY: Color = rgb(167, 199, 214);
pub const ROSE: Color = rgb(156, 76, 88);
pub const GREEN: Color = rgb(86, 124, 77);
pub const CREAM: Color = rgb(255, 251, 238);
pub const CURTAIN: Color = rgb(113, 33, 44);
pub const NIGHT: Color = rgb(28, 31, 51);
pub const NEON: Color = rgb(72, 219, 218);
pub const SLATE: Color = rgb(61, 72, 88);

#[derive(Resource, Clone)]
pub struct Fonts {
    pub regular: Handle<Font>,
    pub bold: Handle<Font>,
}

impl Fonts {
    pub fn font(&self, bold: bool) -> FontSource {
        let handle = if bold {
            self.bold.clone()
        } else {
            self.regular.clone()
        };
        FontSource::Handle(handle)
    }
}

pub fn load_fonts(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let regular =
        Font::from_bytes(include_bytes!("../assets/fonts/ComicNeue-Regular.ttf").to_vec());
    let bold = Font::from_bytes(include_bytes!("../assets/fonts/ComicNeue-Bold.ttf").to_vec());

    commands.insert_resource(Fonts {
        regular: fonts.add(regular),
        bold: fonts.add(bold),
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn bundled_fonts_are_valid() {
        for bytes in [
            include_bytes!("../assets/fonts/ComicNeue-Regular.ttf").as_slice(),
            include_bytes!("../assets/fonts/ComicNeue-Bold.ttf").as_slice(),
        ] {
            let signature = u32::from_be_bytes(bytes[..4].try_into().unwrap());
            assert!(
                signature == 0x0001_0000 || &signature.to_be_bytes() == b"OTTO",
                "Comic Neue should be a TrueType or OpenType font"
            );
            super::Font::from_bytes(bytes.to_vec());
        }
    }
}
