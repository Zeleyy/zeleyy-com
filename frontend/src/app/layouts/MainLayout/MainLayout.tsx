import { type ReactNode } from "react";
import { MainHeader } from "@/widgets/header";

interface MainLayoutProps {
    children?: ReactNode;
}

export const MainLayout = ({ children }: MainLayoutProps) => {
    return (
        <>
            <MainHeader />
            <main>{children}</main>
        </>
    );
};
