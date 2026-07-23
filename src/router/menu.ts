export interface MenuItem {
	title: string;
	path: string;
	icon: string;
	children?: MenuItem[];
}

export const menus: MenuItem[] = [
	{ title: "首页", path: "/index", icon: "home" },
	{ title: "加速服务", path: "/server", icon: "zap" },
	{ title: "系统代理", path: "/proxy", icon: "deployment-unit" },
	{ title: "设置", path: "/setting", icon: "settings" },
	{ title: "帮助中心", path: "/help", icon: "star" },
	{
		title: "应用",
		path: "/plugin",
		icon: "app-window",
		children: [
			{ title: "NPM加速", path: "/plugin/node", icon: "thumbs-up" },
			{ title: "Git.exe代理", path: "/plugin/git", icon: "github" },
			{ title: "PIP加速", path: "/plugin/pip", icon: "lightbulb" },
			{ title: "网络检测", path: "/plugin/free-eye", icon: "eye" },
		],
	},
];
