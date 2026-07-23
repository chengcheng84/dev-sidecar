<script setup lang="ts">
import { SidebarProvider, SidebarInset, SidebarTrigger } from '@/components/ui/sidebar'
import AppSidebar from '@/components/AppSidebar.vue'
</script>

<template>
  <SidebarProvider defaultOpen>
    <AppSidebar />

    <SidebarInset>
      <header class="flex h-14 items-center gap-4 border-b px-4">
        <SidebarTrigger />
      </header>
      <div class="flex-1 overflow-auto">
        <router-view />
      </div>
    </SidebarInset>
  </SidebarProvider>
</template>
