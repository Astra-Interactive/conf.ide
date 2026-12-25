use crate::model::RootArguments;
use std::ffi::OsString;
use std::path::PathBuf;

pub(crate) fn split_root_arguments(arguments: &[OsString]) -> RootArguments {
    let mut remaining = arguments.iter();
    let mut root = None;
    let mut rest = Vec::new();
    while let Some(argument) = remaining.next() {
        let value = if argument == "--root" {
            remaining.next()
        } else {
            None
        };
        match value {
            Some(value) => root = Some(PathBuf::from(value)),
            None => rest.push(argument.clone()),
        }
    }
    RootArguments { root, rest }
}
