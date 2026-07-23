<script setup lang="ts">
import { computed, defineComponent } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { menus, type MenuItem } from '@/router/menu'
import {
  Sidebar,
  SidebarHeader,
  SidebarContent,
  SidebarGroup,
  SidebarGroupContent,
  SidebarMenu,
  SidebarMenuItem,
  SidebarMenuButton,
  SidebarMenuSub,
  SidebarMenuSubItem,
  SidebarMenuSubButton,
  SidebarFooter,
  SidebarSeparator
} from '@/components/ui/sidebar'
import {
  Home,
  Zap,
  Network,
  Settings,
  Star,
  AppWindow,
  ThumbsUp,
  GitBranch,
  Lightbulb,
  Eye,
} from '@lucide/vue'

const route = useRoute()
const router = useRouter()

const iconMap: Record<string, ReturnType<typeof defineComponent>> = {
  home: Home,
  zap: Zap,
  'deployment-unit': Network,
  settings: Settings,
  star: Star,
  'app-window': AppWindow,
  'thumbs-up': ThumbsUp,
  github: GitBranch,
  lightbulb: Lightbulb,
  eye: Eye,
}

const currentPath = computed(() => route.path)

function isActive(item: MenuItem): boolean {
  if (item.path === currentPath.value) return true
  if (item.children) {
    return item.children.some((child) => child.path === currentPath.value)
  }
  return false
}

function navigate(path: string) {
  router.push(path)
}
</script>

<template>
  <Sidebar collapsible="icon">
    <SidebarHeader>
      <SidebarMenu>
        <SidebarMenuItem>
          <SidebarMenuButton size="lg" tooltip="DevSidecar">
            <div class="flex aspect-square size-8 items-center justify-center rounded-lg bg-sidebar-primary text-sidebar-primary-foreground">
              <Zap class="size-4" />
            </div>
            <div class="grid flex-1 text-left text-sm leading-tight">
              <span class="truncate font-semibold">DevSidecar</span>
              <span class="truncate text-xs">开发者辅助工具</span>
            </div>
          </SidebarMenuButton>
        </SidebarMenuItem>
      </SidebarMenu>
    </SidebarHeader>

    <SidebarContent>
      <SidebarGroup>
        <SidebarGroupContent>
          <SidebarMenu>
            <template v-for="item in menus" :key="item.path">
              <SidebarMenuItem v-if="item.children && item.children.length">
                <SidebarMenuButton
                  :isActive="isActive(item)"
                  :tooltip="item.title"
                  @click="navigate(item.children[0].path)"
                >
                  <component :is="iconMap[item.icon]" />
                  <span>{{ item.title }}</span>
                </SidebarMenuButton>
                <SidebarMenuSub>
                  <SidebarMenuSubItem v-for="child in item.children" :key="child.path">
                    <SidebarMenuSubButton
                      :isActive="currentPath === child.path"
                      @click="navigate(child.path)"
                    >
                      <component :is="iconMap[child.icon]" />
                      <span>{{ child.title }}</span>
                    </SidebarMenuSubButton>
                  </SidebarMenuSubItem>
                </SidebarMenuSub>
              </SidebarMenuItem>

              <SidebarMenuItem v-else>
                <SidebarMenuButton
                  :isActive="currentPath === item.path"
                  :tooltip="item.title"
                  @click="navigate(item.path)"
                >
                  <component :is="iconMap[item.icon]" />
                  <span>{{ item.title }}</span>
                </SidebarMenuButton>
              </SidebarMenuItem>
            </template>
          </SidebarMenu>
        </SidebarGroupContent>
      </SidebarGroup>
    </SidebarContent>

    <SidebarSeparator />

    <SidebarFooter>
      <SidebarMenu>
        <SidebarMenuItem>
          <SidebarMenuButton tooltip="版本信息">
            <span class="truncate text-xs text-muted-foreground">v0.1.0</span>
          </SidebarMenuButton>
        </SidebarMenuItem>
      </SidebarMenu>
    </SidebarFooter>
  </Sidebar>
</template>
