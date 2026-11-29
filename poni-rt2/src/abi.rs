pub unsafe trait HasHeader {}

pub trait AsScript {
    const TYPE_NAME: &'static str;
}

pub trait AsArg<'a> {
    type ArgTy : AsScript;

    fn from_abi(arg: &'a Self::ArgTy) -> Self;
}

pub trait AsReturn : AsScript {
    type ReturnTy;

    fn to_abi(self) -> Self::ReturnTy;
}

