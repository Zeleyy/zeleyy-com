import styles from "./GithubRepo.module.scss";
import { Flex } from "@/shared/ui";
import { getLanguageColor } from "../../../lib/utils";
import type { GithubRepoModel } from "../../../model/types";
import { GithubLink } from "../GithubLink";

export const GithubRepo = ({ name, htmlUrl, description, language }: GithubRepoModel) => {
    return (
        <Flex direction="column" gap="xs" className={styles.githubRepo}>
            <GithubLink href={htmlUrl}>{name}</GithubLink>
            <span className={styles.githubRepo__desc}>{description || ""}</span>
            <div className={styles.githubRepo__stats}>
                <span className={styles.githubRepo__lang}>
                    {language ? (
                        <>
                            <span
                                className={styles.githubRepo__color}
                                style={{ backgroundColor: getLanguageColor(language) }}
                            ></span>
                            {language}
                        </>
                    ) : null}
                </span>
            </div>
        </Flex>
    );
};
