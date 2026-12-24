use serde::{Deserialize, Serialize};

/// Broad file families. Kept to six colours plus neutrals on purpose: more hues
/// than that stop being distinguishable, especially for colour-blind users.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[repr(u8)]
pub enum Kind {
    Other = 0,
    Media = 1,
    Code = 2,
    Archive = 3,
    Doc = 4,
    App = 5,
    Image = 6,
    Folder = 7,
}

pub const KIND_COUNT: usize = 8;

impl Kind {
    pub const ALL: [Kind; KIND_COUNT] = [
        Kind::Other,
        Kind::Media,
        Kind::Code,
        Kind::Archive,
        Kind::Doc,
        Kind::App,
        Kind::Image,
        Kind::Folder,
    ];

    pub fn of_file(name: &str) -> Kind {
        let Some((stem, ext)) = name.rsplit_once('.') else {
            return Kind::Other;
        };
        if stem.is_empty() || ext.len() > 12 {
            return Kind::Other;
        }
        let mut buf = [0u8; 12];
        let b = &mut buf[..ext.len()];
        b.copy_from_slice(ext.as_bytes());
        b.make_ascii_lowercase();
        match &*b {
            b"mp4" | b"mov" | b"mkv" | b"avi" | b"webm" | b"m4v" | b"wmv" | b"flv" | b"mpg"
            | b"mpeg" | b"m2ts" | b"mts" | b"braw" | b"mxf" | b"mp3" | b"wav" | b"flac"
            | b"aac" | b"m4a" | b"ogg" | b"opus" | b"aiff" | b"aif" | b"wma" | b"caf" => Kind::Media,
            b"js" | b"mjs" | b"cjs" | b"ts" | b"tsx" | b"jsx" | b"rs" | b"py" | b"pyc" | b"go"
            | b"java" | b"class" | b"kt" | b"swift" | b"c" | b"h" | b"cc" | b"cpp" | b"hpp"
            | b"cs" | b"rb" | b"php" | b"sh" | b"ps1" | b"html" | b"css" | b"scss" | b"json"
            | b"yaml" | b"yml" | b"toml" | b"xml" | b"map" | b"sql" | b"vue" | b"svelte"
            | b"rlib" | b"rmeta" | b"o" | b"obj" | b"a" | b"lib" | b"pdb" | b"wasm" | b"pack"
            | b"idx" | b"lock" | b"gguf" | b"safetensors" | b"onnx" | b"pt" | b"ckpt" => Kind::Code,
            b"zip" | b"rar" | b"7z" | b"tar" | b"gz" | b"tgz" | b"bz2" | b"xz" | b"zst" | b"dmg"
            | b"iso" | b"img" | b"pkg" | b"msi" | b"cab" | b"deb" | b"rpm" | b"jar" | b"apk"
            | b"ipa" | b"vhd" | b"vhdx" | b"vmdk" | b"qcow2" | b"vdi" | b"wim" | b"bak" => {
                Kind::Archive
            }
            b"pdf" | b"doc" | b"docx" | b"xls" | b"xlsx" | b"xlsm" | b"ppt" | b"pptx" | b"txt"
            | b"md" | b"rtf" | b"csv" | b"tsv" | b"pages" | b"numbers" | b"key" | b"odt"
            | b"epub" | b"log" | b"db" | b"sqlite" | b"sqlite3" | b"mdb" | b"accdb" | b"pst"
            | b"ost" | b"eml" | b"parquet" => Kind::Doc,
            b"exe" | b"dll" | b"dylib" | b"so" | b"sys" | b"node" | b"framework" | b"app"
            | b"appx" | b"msix" | b"bin" | b"dat" | b"pak" | b"ucas" | b"utoc" | b"vpk"
            | b"asar" | b"assets" | b"bundle" | b"car" | b"ttf" | b"otf" | b"woff2" => Kind::App,
            b"jpg" | b"jpeg" | b"png" | b"gif" | b"heic" | b"heif" | b"webp" | b"avif" | b"tif"
            | b"tiff" | b"bmp" | b"svg" | b"ico" | b"icns" | b"raw" | b"cr2" | b"cr3" | b"nef"
            | b"arw" | b"dng" | b"psd" | b"psb" | b"ai" | b"sketch" | b"fig" | b"blend"
            | b"xcf" => Kind::Image,
            _ => Kind::Other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn classifies() {
        assert_eq!(Kind::of_file("A.MP4"), Kind::Media);
        assert_eq!(Kind::of_file(".zip"), Kind::Other);
        assert_eq!(Kind::of_file("şişko.türkçeuzantı"), Kind::Other);
        assert_eq!(Kind::of_file("x."), Kind::Other);
    }
}
