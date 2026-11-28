pub unsafe trait HasHeader {}

pub trait AsScript {
    const TYPE_NAME: &'static str;
}

pub trait AsArg<'a> : AsScript {
    type ArgTy;

    fn from(arg: &'a Self::ArgTy) -> Self;
}

pub trait AsReturn : AsScript {
    type ReturnTy;

    fn to(self) -> Self::ReturnTy;
}

