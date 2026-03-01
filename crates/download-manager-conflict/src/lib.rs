//! Conflict resolution strategies for existing download targets.

pub mod resolvers;

pub use resolvers::{
    ErrorResolver, OverwriteResolver, RenameResolver, ResumeResolver, SkipResolver, resolve,
};

#[cfg(test)]
mod tests {
    use super::resolvers::*;
    use download_manager_core::traits::conflict::{ConflictAction, ConflictContext, ConflictResolver};
    use download_manager_core::types::id::DownloadId;
    use download_manager_core::types::policy::ConflictPolicy;

    fn make_context(path: &str, existing_size: u64, expected_size: Option<u64>) -> ConflictContext {
        ConflictContext {
            id: DownloadId::from_raw(1),
            path: std::path::PathBuf::from(path),
            existing_size,
            expected_size,
        }
    }

    #[test]
    fn skip_resolver_returns_skip() {
        let ctx = make_context("/tmp/file.txt", 100, Some(200));
        match SkipResolver.resolve(&ctx) {
            ConflictAction::Skip => {}
            _ => panic!("expected Skip"),
        }
    }

    #[test]
    fn overwrite_resolver_returns_overwrite() {
        let ctx = make_context("/tmp/file.txt", 100, Some(200));
        match OverwriteResolver.resolve(&ctx) {
            ConflictAction::Overwrite => {}
            _ => panic!("expected Overwrite"),
        }
    }

    #[test]
    fn error_resolver_returns_abort() {
        let ctx = make_context("/tmp/file.txt", 100, Some(200));
        match ErrorResolver.resolve(&ctx) {
            ConflictAction::Abort => {}
            _ => panic!("expected Abort"),
        }
    }

    #[test]
    fn resume_resolver_resumes_when_smaller() {
        let ctx = make_context("/tmp/file.txt", 100, Some(200));
        match ResumeResolver.resolve(&ctx) {
            ConflictAction::Resume => {}
            _ => panic!("expected Resume"),
        }
    }

    #[test]
    fn resume_resolver_skips_when_complete() {
        let ctx = make_context("/tmp/file.txt", 200, Some(200));
        match ResumeResolver.resolve(&ctx) {
            ConflictAction::Skip => {}
            _ => panic!("expected Skip when file is already complete"),
        }
    }

    #[test]
    fn resume_resolver_skips_when_no_expected_size() {
        let ctx = make_context("/tmp/file.txt", 100, None);
        match ResumeResolver.resolve(&ctx) {
            ConflictAction::Skip => {}
            _ => panic!("expected Skip when no expected size"),
        }
    }

    #[test]
    fn rename_resolver_generates_correct_path_with_extension() {
        let ctx = make_context("/tmp/file.txt", 100, Some(200));
        let resolver = RenameResolver::new(1);
        match resolver.resolve(&ctx) {
            ConflictAction::Rename(path) => assert_eq!(path, "/tmp/file (1).txt"),
            _ => panic!("expected Rename"),
        }
    }

    #[test]
    fn rename_resolver_generates_correct_path_without_extension() {
        let ctx = make_context("/tmp/Makefile", 100, Some(200));
        let resolver = RenameResolver::new(2);
        match resolver.resolve(&ctx) {
            ConflictAction::Rename(path) => assert_eq!(path, "/tmp/Makefile (2)"),
            _ => panic!("expected Rename"),
        }
    }

    #[test]
    fn resolve_function_dispatches_correctly() {
        let ctx = make_context("/tmp/file.txt", 100, Some(200));
        match resolve(&ConflictPolicy::Skip, &ctx) {
            ConflictAction::Skip => {}
            _ => panic!("expected Skip"),
        }
        match resolve(&ConflictPolicy::Overwrite, &ctx) {
            ConflictAction::Overwrite => {}
            _ => panic!("expected Overwrite"),
        }
        match resolve(&ConflictPolicy::Error, &ctx) {
            ConflictAction::Abort => {}
            _ => panic!("expected Abort"),
        }
        match resolve(&ConflictPolicy::Resume, &ctx) {
            ConflictAction::Resume => {}
            _ => panic!("expected Resume"),
        }
        match resolve(&ConflictPolicy::Rename, &ctx) {
            ConflictAction::Rename(p) => assert_eq!(p, "/tmp/file (1).txt"),
            _ => panic!("expected Rename"),
        }
    }
}
