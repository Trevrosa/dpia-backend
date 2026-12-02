use std::fmt::{self, Write};

pub trait Ser {
    fn serialize(&self) -> Result<String, fmt::Error> {
        let mut s = String::new();
        self.serialize_to(&mut s)?;
        Ok(s)
    }
    fn serialize_to(&self, w: &mut dyn Write) -> fmt::Result;
}


// <len>%<val1>,<val..>
impl<T: Ser> Ser for &[T] {
    fn serialize_to(&self, w: &mut dyn Write) -> fmt::Result {
        let vals_len = self.len();
        write!(w, "{vals_len}%")?;
        for (i, val) in self.iter().enumerate() {
            val.serialize_to(w)?;
            if i < vals_len {
                w.write_char(',')?;
            }
        }
        Ok(())
    }
}

impl<const N: usize, T: Ser> Ser for [T; N] {
    fn serialize_to(&self, w: &mut dyn Write) -> fmt::Result {
        self.as_slice().serialize_to(w)
    }
}

impl<T: Ser> Ser for Vec<T> {
    fn serialize_to(&self, w: &mut dyn Write) -> fmt::Result {
        self.as_slice().serialize_to(w)
    }
}

macro_rules! impl_ser {
    ($($t:ty),+) => {
        $(
            impl Ser for $t {
                fn serialize_to(&self, w: &mut dyn Write) -> fmt::Result {
                    write!(w, "{self}")
                }
            }
        )+
    };
}

impl_ser!(u8, u16, u32, u64, u128, String, &str, bool);

pub trait StructVals {
    fn vals(self) -> Vec<Box<dyn Ser>>;
}

// !<val1>,<val..>.
impl<T: StructVals + Clone> Ser for T {
    fn serialize_to(&self, w: &mut dyn Write) -> fmt::Result {
        let vals = self.clone().vals();
        w.write_char('!')?;
        write!(w, "!")?;
        for (i, val) in vals.iter().enumerate() {
            val.serialize_to(w)?;
            if i < vals.len() {
                w.write_char(',')?;
            }
        }
        w.write_char('.')?;
        Ok(())
    }
}