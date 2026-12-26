import { Flex } from "@/shared/ui";
import { GithubCard, LinksCard } from "@/widgets/card";
import { MainLayout } from "./layouts";

const App = () => {
    return (
        <MainLayout>
            <Flex
                size="page-md"
                direction="column"
                align="center"
                gap="xl"
                container
                mt="xl"
                mb="xl"
                fullWidth
            >
                <GithubCard />
                <LinksCard />
            </Flex>
        </MainLayout>
    );
};

export default App;
