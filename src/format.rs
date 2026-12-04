use std::fmt::{self, Write};

pub trait Ser {
    fn serialize(&self) -> String {
        let mut s = String::new();
        self.serialize_to(&mut s)
            .expect("writing to string is infallible");
        s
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
            if i < vals_len - 1 {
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

impl_ser!(u8, u16, u32, u64, u128, bool);

impl Ser for &str {
    fn serialize_to(&self, w: &mut dyn Write) -> fmt::Result {
        if self.contains(',') || self.contains('.') {
            Err(fmt::Error)
        } else {
            write!(w, "{self}")
        }
    }
}

impl Ser for String {
    fn serialize_to(&self, w: &mut dyn Write) -> fmt::Result {
        self.as_str().serialize_to(w)
    }
}

pub trait StructVals {
    fn vals(self) -> Vec<Box<dyn Ser>>;
}

// !<val1>,<val..>.
impl<T: StructVals + Clone> Ser for T {
    fn serialize_to(&self, w: &mut dyn Write) -> fmt::Result {
        let vals = self.clone().vals();
        w.write_char('!')?;
        for (i, val) in vals.iter().enumerate() {
            val.serialize_to(w)?;
            if i < vals.len() - 1 {
                w.write_char(',')?;
            }
        }
        w.write_char('.')?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_list() {
        let a: &[u32] = &[];
        assert_eq!(a.serialize(), "0%");
    }

    #[test]
    fn structs() {
        #[derive(Clone, Copy)]
        struct A {
            d: u32,
            g: bool,
        }
        impl StructVals for A {
            fn vals(self) -> Vec<Box<dyn Ser>> {
                vec![Box::new(self.d), Box::new(self.g)]
            }
        }
        let a = A { d: 1, g: false };
        let a_ser = "!1,false.";
        assert_eq!(a.serialize(), a_ser);

        #[derive(Clone)]
        struct B {
            a: A,
            b: Vec<A>,
        }
        impl StructVals for B {
            fn vals(self) -> Vec<Box<dyn Ser>> {
                vec![Box::new(self.a), Box::new(self.b)]
            }
        }
        let b = B { b: vec![a; 2], a };
        assert_eq!(b.serialize(), format!("!{a_ser},2%{a_ser},{a_ser}."));
    }

    use crate::safety::*;
    #[test]
    fn defs() {
        let def = Defs {
            defs: vec![
                Def {
                    rules: vec![
                        Rule {
                            humidity: [1, 2],
                            level: "hi".to_string(),
                        },
                        Rule {
                            humidity: [3, 2],
                            level: "two".to_string(),
                        },
                        Rule {
                            humidity: [4, 2],
                            level: "three".to_string(),
                        },
                    ],
                    temperature: 12,
                },
                Def {
                    rules: vec![
                        Rule {
                            humidity: [2, 5],
                            level: "eight".to_string(),
                        },
                        Rule {
                            humidity: [5, 2],
                            level: "nine".to_string(),
                        },
                    ],
                    temperature: 21,
                },
            ],
        };
        let def_ser = "
            !
            2%
              ! 12,
                3%
                ! 2%1,2,hi   .,
                ! 2%3,2,two  .,
                ! 2%4,2,three.
                .,
              ! 21,
                2%
                ! 2%2,5,eight.,
                ! 2%5,2,nine .
                .
            .";
        assert_eq!(def.serialize(), def_ser.replace(' ', "").replace('\n', ""));
    }
}
