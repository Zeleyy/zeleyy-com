import { Theme, useSettingsStore } from "@/shared/lib/stores";

const waitForHydration = () =>
    new Promise<void>((resolve) => {
        if (useSettingsStore.getState()._hasHydrated) {
            resolve();
            return;
        }
        const unsub = useSettingsStore.subscribe((state) => {
            if (state._hasHydrated) {
                unsub();
                resolve();
            }
        });
    });

const resolveSystemTheme = (): Theme => {
    if (typeof window === "undefined" || !window.matchMedia) {
        return Theme.dark;
    }

    const isDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
    return isDark ? Theme.dark : Theme.light;
};

export const bootstrapApp = async (): Promise<void> => {
    await Promise.all([waitForHydration()]);

    const store = useSettingsStore.getState();

    let theme = store.theme;
    if (!theme) {
        theme = resolveSystemTheme();
        store.setTheme(theme);
    } else {
        document.documentElement.setAttribute("data-theme", theme);
    }
};
