use binrw::{BinRead, BinWrite, binrw};
use uuid::{Bytes, Uuid};

#[binrw]
#[brw(little)]
pub enum BinOption<T>
where
    for<'a> T: BinRead<Args<'a> = ()> + BinWrite<Args<'a> = ()>,
{
    #[brw(magic = 0u8)]
    None,
    #[brw(magic = 1u8)]
    Some(T),
}

impl<T> From<Option<T>> for BinOption<T>
where
    for<'a> T: BinRead<Args<'a> = ()> + BinWrite<Args<'a> = ()>,
{
    fn from(value: Option<T>) -> Self {
        match value {
            Some(val) => BinOption::Some(val),
            None => BinOption::None,
        }
    }
}

impl<T> From<BinOption<T>> for Option<T>
where
    for<'a> T: BinRead<Args<'a> = ()> + BinWrite<Args<'a> = ()>,
{
    fn from(value: BinOption<T>) -> Option<T> {
        match value {
            BinOption::Some(val) => Some(val),
            BinOption::None => None,
        }
    }
}

impl<T> BinOption<T>
where
    for<'a> T: BinRead<Args<'a> = ()> + BinWrite<Args<'a> = ()>,
{
    #[allow(dead_code)]
    pub fn is_none(&self) -> bool {
        match self {
            BinOption::Some(_) => false,
            BinOption::None => true,
        }
    }

    pub fn is_some(&self) -> bool {
        match self {
            BinOption::Some(_) => true,
            BinOption::None => false,
        }
    }

    pub fn map<U, F>(self, f: F) -> Option<U>
    where
        F: FnOnce(T) -> U,
    {
        Into::<Option<T>>::into(self).map(f)
    }
}

#[binrw]
#[brw(little)]
pub struct BinUuid {
    bytes: Bytes,
}

impl From<Uuid> for BinUuid {
    fn from(value: Uuid) -> Self {
        BinUuid {
            bytes: *value.as_bytes(),
        }
    }
}

impl From<BinUuid> for Uuid {
    fn from(value: BinUuid) -> Uuid {
        Uuid::from_bytes(value.bytes)
    }
}
