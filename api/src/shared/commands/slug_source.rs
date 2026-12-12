pub trait SlugSource {
    type Source;

    fn source(&self) -> Self::Source;
}
