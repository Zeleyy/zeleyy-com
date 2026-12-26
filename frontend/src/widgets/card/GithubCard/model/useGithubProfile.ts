import { useQuery } from "@tanstack/react-query";
import type { GithubProfileModel } from "../model/types";

export const useGithubProfile = () => {
    return useQuery<GithubProfileModel>({
        queryKey: ["github", "profile"],
        queryFn: async () => {
            const response = await fetch("/api/v1/profiles/github");
            if (!response.ok) {
                throw new Error("Failed to fetch GitHub profile");
            }
            return (await response.json()) as GithubProfileModel;
        },
    });
};
