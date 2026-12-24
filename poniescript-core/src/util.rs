/// The idea with this macro is that, according to the Rust documentation,
/// fmt::Write is supposed to be infallible in terms of pure formatting, i.e.
/// the error would only occur due to the underlying stream.
/// 
/// As such, there is very little reason to try to handle those errors. Instead,
/// we should basically unwrap() every single one. This macro helps make that
/// kind of idea easier to write.
#[macro_export]
macro_rules! inf_write {
	($into:expr, $($arg:tt)*) => {
		ufmt::uwrite!($into, $($arg)*).unwrap()
	}
}

#[macro_export]
macro_rules! inf_writeln {
	($into:expr, $($arg:tt)*) => {
		ufmt::uwriteln!($into, $($arg)*).unwrap()
	}
}

pub struct Indenter {
	pub level: usize,
}

impl ufmt::uDisplay for Indenter {
	fn fmt<W>(&self, f: &mut ufmt::Formatter<'_, W>) -> Result<(), W::Error>
	where
		W: ufmt::uWrite + ?Sized {
		// In order to keep this "somewhat" fast, instead of looping, use a
		// maximum allocation size.
		//
		// I think, however, that the main overhead from Indenter likely comes
		// from the fact that it exists at all...
		let len = match self.level {
			l @ 0..16 => 16 - l,
			_ => 0,
		};
		f.write_str(&"\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t"[len..16])
	}
}

impl std::fmt::Display for Indenter {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		// In order to keep this "somewhat" fast, instead of looping, use a
		// maximum allocation size.
		//
		// I think, however, that the main overhead from Indenter likely comes
		// from the fact that it exists at all...
		let len = match self.level {
			l @ 0..16 => 16 - l,
			_ => 0,
		};
		f.write_str(&"\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t"[len..16])
	}
}
