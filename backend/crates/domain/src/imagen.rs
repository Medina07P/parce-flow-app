/// 500 KB (spec 07f).
pub const MAX_FOTO: usize = 512_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoImagen {
    Jpeg,
    Png,
    Webp,
}

impl TipoImagen {
    /// Por las primeras posiciones del archivo, no por lo que diga su nombre.
    pub fn detectar(bytes: &[u8]) -> Option<Self> {
        if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
            Some(Self::Jpeg)
        } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            Some(Self::Png)
        } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(&b"WEBP"[..]) {
            Some(Self::Webp)
        } else {
            None
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Jpeg => "jpg",
            Self::Png => "png",
            Self::Webp => "webp",
        }
    }

    pub fn mime(self) -> &'static str {
        match self {
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
            Self::Webp => "image/webp",
        }
    }

    pub fn desde_extension(extension: &str) -> Option<Self> {
        [Self::Jpeg, Self::Png, Self::Webp]
            .into_iter()
            .find(|t| t.extension() == extension)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_tipo_sale_del_contenido() {
        let casos: [(&[u8], TipoImagen); 3] = [
            (&[0xFF, 0xD8, 0xFF, 0xE0], TipoImagen::Jpeg),
            (b"\x89PNG\r\n\x1a\nresto", TipoImagen::Png),
            (b"RIFF\x00\x00\x00\x00WEBPresto", TipoImagen::Webp),
        ];
        for (bytes, tipo) in casos {
            assert_eq!(TipoImagen::detectar(bytes), Some(tipo));
        }
        for bytes in [
            &b"<svg></svg>"[..],
            b"",
            b"RIFF\x00\x00\x00\x00WAVE",
            b"RIFF",
        ] {
            assert_eq!(TipoImagen::detectar(bytes), None);
        }
    }

    #[test]
    fn cada_tipo_tiene_extension_y_mime() {
        for (tipo, extension, mime) in [
            (TipoImagen::Jpeg, "jpg", "image/jpeg"),
            (TipoImagen::Png, "png", "image/png"),
            (TipoImagen::Webp, "webp", "image/webp"),
        ] {
            assert_eq!((tipo.extension(), tipo.mime()), (extension, mime));
            assert_eq!(TipoImagen::desde_extension(extension), Some(tipo));
        }
        assert_eq!(TipoImagen::desde_extension("gif"), None);
    }
}
