import { useQuery } from "@tanstack/react-query";
import type { GithubRepoModel } from "../model/types";

export const useGithubRepos = () => {
    return useQuery<GithubRepoModel[]>({
        queryKey: ["github", "repos"],
        queryFn: async () => {
            const response = await fetch("/api/v1/profiles/github/repos");
            const data = await response.json();
            return Array.isArray(data) ? data : [];
        },
    });
};
