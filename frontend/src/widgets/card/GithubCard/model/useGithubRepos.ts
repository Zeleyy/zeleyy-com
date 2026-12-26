import { useQuery } from "@tanstack/react-query";
import type { GithubRepoModel } from "../model/types";

export const useGithubRepos = () => {
    return useQuery<GithubRepoModel[]>({
        queryKey: ["github", "repos"],
        queryFn: async () => {
            const response = await fetch("/api/v1/profiles/github/repos");
            if (!response.ok) {
                throw new Error("Failed to fetch GitHub repos");
            }
            const data: unknown = await response.json();
            return Array.isArray(data) ? (data as GithubRepoModel[]) : [];
        },
    });
};
