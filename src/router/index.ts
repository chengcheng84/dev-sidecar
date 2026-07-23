import { createRouter, createWebHashHistory } from "vue-router";
import IndexPage from "@/pages/IndexPage.vue";
import ServerPage from "@/pages/ServerPage.vue";
import ProxyPage from "@/pages/ProxyPage.vue";
import SettingPage from "@/pages/SettingPage.vue";
import HelpPage from "@/pages/HelpPage.vue";
import NodePage from "@/pages/plugin/NodePage.vue";
import GitPage from "@/pages/plugin/GitPage.vue";
import PipPage from "@/pages/plugin/PipPage.vue";
import FreeEyePage from "@/pages/plugin/FreeEyePage.vue";

const routes = [
	{ path: "/", redirect: "/index" },
	{ path: "/index", name: "index", component: IndexPage },
	{ path: "/server", name: "server", component: ServerPage },
	{ path: "/proxy", name: "proxy", component: ProxyPage },
	{ path: "/setting", name: "setting", component: SettingPage },
	{ path: "/help", name: "help", component: HelpPage },
	{ path: "/plugin/node", name: "plugin-node", component: NodePage },
	{ path: "/plugin/git", name: "plugin-git", component: GitPage },
	{ path: "/plugin/pip", name: "plugin-pip", component: PipPage },
	{ path: "/plugin/free-eye", name: "plugin-free-eye", component: FreeEyePage },
];

const router = createRouter({
	history: createWebHashHistory(),
	routes,
});

export default router;
