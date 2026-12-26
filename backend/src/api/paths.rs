pub const API_V1: &str = "/api/v1";

pub mod v1 {
    pub mod profiles {
        use super::super::API_V1;
        use const_format::concatcp;

        pub const GITHUB: &str = "/profiles/github";
        pub const GITHUB_FULL: &str = concatcp!(API_V1, GITHUB);
        pub const GITHUB_REPOS: &str = "/profiles/github/repos";
        pub const GITHUB_REPOS_FULL: &str = concatcp!(API_V1, GITHUB_REPOS);
    }
}
