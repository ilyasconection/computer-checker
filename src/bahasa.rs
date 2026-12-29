use std::cell::Cell;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Bahasa {
    #[default]
    En,
    Id,
    Zh,
}

pub const SEMUA: [Bahasa; 3] = [Bahasa::En, Bahasa::Id, Bahasa::Zh];

impl Bahasa {
    pub fn nama(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Id => "Bahasa Indonesia",
            Self::Zh => "简体中文",
        }
    }

    pub fn kode(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Id => "id",
            Self::Zh => "zh-Hans",
        }
    }
}

pub type Kata = [&'static str; 3];

thread_local! {
    static KINI: Cell<Bahasa> = const { Cell::new(Bahasa::En) };
}

pub fn kini() -> Bahasa {
    KINI.get()
}

pub fn pasang(b: Bahasa) {
    KINI.set(b);
}

pub fn pilih(k: Kata) -> &'static str {
    k[kini() as usize]
}

macro_rules! t {
    ($en:literal, $id:literal, $zh:literal $(,)?) => {
        $crate::bahasa::pilih([$en, $id, $zh])
    };
}

macro_rules! f {
    ($en:literal, $id:literal, $zh:literal $(,)?) => {
        match $crate::bahasa::kini() {
            $crate::bahasa::Bahasa::En => format!($en),
            $crate::bahasa::Bahasa::Id => format!($id),
            $crate::bahasa::Bahasa::Zh => format!($zh),
        }
    };
}

pub(crate) use {f, t};

pub fn ribuan(n: u64) -> String {
    let pemisah = if kini() == Bahasa::Id { '.' } else { ',' };
    let s = n.to_string();
    let mut hasil = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            hasil.push(pemisah);
        }
        hasil.push(c);
    }
    hasil
}

pub fn desimal(n: f64) -> String {
    let s = format!("{n:.1}");
    if kini() == Bahasa::Id {
        s.replace('.', ",")
    } else {
        s
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Galat {
    pub kata: Kata,
    pub rinci: String,
}

impl From<Kata> for Galat {
    fn from(kata: Kata) -> Self {
        Self {
            kata,
            rinci: String::new(),
        }
    }
}

impl Galat {
    pub fn dengan(kata: Kata, rinci: impl std::fmt::Display) -> Self {
        Self {
            kata,
            rinci: rinci.to_string(),
        }
    }

    pub fn teks(&self) -> String {
        if self.rinci.is_empty() {
            pilih(self.kata).into()
        } else {
            format!("{} ({})", pilih(self.kata), self.rinci)
        }
    }
}

pub const VGA_HENTI: Kata = [
    "The graphics card stopped responding during the test",
    "VGA berhenti merespons di tengah uji",
    "测试过程中显卡停止响应",
];

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn angka_menurut_bahasa() {
        pasang(Bahasa::Id);
        assert_eq!(ribuan(1234567), "1.234.567");
        assert_eq!(desimal(24.5), "24,5");
        pasang(Bahasa::En);
        assert_eq!(ribuan(1234567), "1,234,567");
        assert_eq!(desimal(24.5), "24.5");
        assert_eq!(Bahasa::default(), Bahasa::En);
    }
}
