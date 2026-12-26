export interface GithubProfileModel {
    login: string;
    avatarUrl: string;
    htmlUrl: string;
    publicRepos: number;
    followers: number;
    following: number;
}

export interface GithubRepoModel {
    name: string;
    htmlUrl: string;
    description: string | null;
    language: string | null;
}
