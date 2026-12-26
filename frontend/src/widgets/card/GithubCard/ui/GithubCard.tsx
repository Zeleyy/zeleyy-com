import styles from "./GithubCard.module.scss";
import { Skeleton } from "@/shared/ui";
import { ProfileCard } from "../../ProfileCard";
import { useGithubProfile, useGithubRepos } from "../model";
import { GithubLink, GithubRepo } from "./components";

export const GithubCard = () => {
    const { data: profile, isLoading } = useGithubProfile();
    const { data: repos, isLoading: isReposLoading, isError: isRepoError } = useGithubRepos();

    return (
        <ProfileCard>
            <div className={styles.github} id="github-card">
                <div className={styles.github__header}>
                    {isLoading ? (
                        <Skeleton className={styles.github__avatar} />
                    ) : (
                        <img
                            src={profile?.avatarUrl}
                            alt="GitHub Avatar"
                            className={styles.github__avatar}
                            loading="lazy"
                        />
                    )}
                    <div className={styles.github__user}>
                        <h3 className={styles.github__login}>
                            {isLoading ? (
                                <Skeleton maxWidth={120} height={32} radius="sm" />
                            ) : (
                                profile?.login
                            )}
                        </h3>
                        <GithubLink href={isLoading ? "#" : profile?.htmlUrl}>
                            {isLoading ? (
                                <Skeleton maxWidth={150} height={20} radius="sm" />
                            ) : (
                                profile?.htmlUrl?.split("://")[1]
                            )}
                        </GithubLink>
                    </div>
                </div>

                <div className={styles.github__stats}>
                    <div className={styles.github__stat}>
                        <span className={styles.github__statCount}>
                            {isLoading ? (
                                <Skeleton width={22} height={24} radius="sm" />
                            ) : (
                                profile?.publicRepos
                            )}
                        </span>
                        <span className={styles.github__statLabel}>репозиториев</span>
                    </div>
                    <div className={styles.github__stat}>
                        <span className={styles.github__statCount}>
                            {isLoading ? (
                                <Skeleton width={22} height={24} radius="sm" />
                            ) : (
                                profile?.followers
                            )}
                        </span>
                        <span className={styles.github__statLabel}>подписчиков</span>
                    </div>
                    <div className={styles.github__stat}>
                        <span className={styles.github__statCount}>
                            {isLoading ? (
                                <Skeleton width={22} height={24} radius="sm" />
                            ) : (
                                profile?.following
                            )}
                        </span>
                        <span className={styles.github__statLabel}>подписок</span>
                    </div>
                </div>

                <div className={styles.github__repos}>
                    <h4 className={styles.github__reposTitle}>Репозитории</h4>
                    {isRepoError ? (
                        <div>Ошибка загрузки</div>
                    ) : (
                        <div id="github-repos-container" className={styles.github__reposList}>
                            {isReposLoading ? (
                                <>
                                    <Skeleton height={77} radius="sm" />
                                    <Skeleton height={77} radius="sm" />
                                </>
                            ) : (
                                repos?.map((e) => (
                                    <GithubRepo
                                        key={e.name}
                                        name={e.name}
                                        htmlUrl={e.htmlUrl}
                                        description={e.description}
                                        language={e.language}
                                    />
                                ))
                            )}
                        </div>
                    )}
                </div>
            </div>
        </ProfileCard>
    );
};
