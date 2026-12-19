pub trait IterExt: Iterator {
    fn single_or_none(self) -> Result<Option<Self::Item>, error::MoreThanOneError>
    where
        Self: Sized,
    {
        let mut it = self;
        match it.next() {
            Some(first) => match it.next() {
                Some(_) => Err(error::MoreThanOneError),
                None => Ok(Some(first)),
            },
            None => Ok(None),
        }
    }
}

impl<T: Iterator + ?Sized> IterExt for T {}

pub mod error;
