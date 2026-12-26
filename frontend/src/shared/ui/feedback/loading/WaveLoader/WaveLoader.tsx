import styles from "./WaveLoader.module.scss";

interface WaveLoaderProps {
    isLoading?: boolean;
}

export const WaveLoader = ({ isLoading }: WaveLoaderProps) => {
    return isLoading ? <div className={styles.waveOverlay}></div> : null;
};
