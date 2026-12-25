use inkwell::targets::{FileType, InitializationConfig, Target, TargetMachineOptions, TargetTriple};

pub fn compile_to_object(module: &inkwell::module::Module, mut write: Box<dyn std::io::Write>) -> std::io::Result<()> {
    Target::initialize_x86(&InitializationConfig::default());

    let triple = TargetTriple::create("x86_64-pc-linux-gnu");
    let target = Target::from_triple(&triple).unwrap();
    let options = TargetMachineOptions::default();

    let target_machine = target.create_target_machine_from_options(&triple, options)
        .unwrap();

    let buffer = target_machine.write_to_memory_buffer(module, FileType::Object)
        .unwrap();

    write.write_all(buffer.as_slice())
}