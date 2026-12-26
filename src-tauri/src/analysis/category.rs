//! Categoria visual (cor) de um arquivo, pela extensão.

/// Categoria visual (cor) de um arquivo pela extensão.
pub fn category(name: &str) -> &'static str {
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "mp4" | "mkv" | "avi" | "mov" | "wmv" | "webm" | "flv" | "m4v" | "mts" => "video",
        "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "heic" | "raw" | "cr2" | "nef" | "psd"
        | "tif" | "tiff" | "svg" => "image",
        "mp3" | "wav" | "flac" | "aac" | "ogg" | "m4a" | "wma" => "audio",
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "txt" | "odt" | "csv" | "md"
        | "epub" => "doc",
        "zip" | "rar" | "7z" | "tar" | "gz" | "xz" | "bz2" | "iso" | "img" | "vhd" | "vhdx" => {
            "archive"
        }
        "exe" | "msi" | "msix" | "dll" | "sys" | "appx" => "app",
        "rs" | "js" | "ts" | "tsx" | "jsx" | "py" | "cs" | "cpp" | "c" | "h" | "java" | "go"
        | "lua" | "luau" | "json" | "html" | "css" | "pdb" | "obj" | "lib" | "rlib" => "code",
        "pak" | "unity3d" | "assets" | "bundle" | "upk" | "uasset" | "vpk" | "bsa" | "ucas" | "utoc" => "game",
        _ => "other",
    }
}

pub fn category_label(cat: &str) -> &'static str {
    match cat {
        "video" => "Vídeos",
        "image" => "Imagens",
        "audio" => "Músicas e áudio",
        "doc" => "Documentos",
        "archive" => "Compactados e imagens de disco",
        "app" => "Programas e instaladores",
        "code" => "Código e builds",
        "game" => "Arquivos de jogos",
        _ => "Outros",
    }
}
