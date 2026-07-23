<script setup lang="ts">
import { onMounted } from "vue";
import { useSettings } from "@/lib/use-settings";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { Input } from "@/components/ui/input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import { NumberField, NumberFieldContent, NumberFieldDecrement, NumberFieldIncrement, NumberFieldInput } from "@/components/ui/number-field";
import { Separator } from "@/components/ui/separator";
import { Save, RotateCcw, RefreshCw, RefreshCwOff } from "lucide-vue-next";

const { settings, loading, saving, load, save, reset } = useSettings();

const themeOptions = [
  { label: "亮色", value: "light" },
  { label: "暗色", value: "dark" },
  { label: "跟随系统", value: "system" },
];

const showShutdownTipOptions = [
  { label: "显示", value: "true" },
  { label: "隐藏", value: "false" },
];

const closeStrategyOptions = [
  { label: "弹出提示", value: "0" },
  { label: "直接退出", value: "1" },
  { label: "最小化到系统托盘", value: "2" },
];

const startShowWindowOptions = [
  { label: "打开窗口", value: "true" },
  { label: "隐藏窗口", value: "false" },
];

const autoCheckedOptions = [
  { label: "开启", value: "true" },
  { label: "关闭", value: "false" },
];

const skipPreReleaseOptions = [
  { label: "忽略", value: "true" },
  { label: "不忽略", value: "false" },
];

async function handleSave() {
  await save();
}

async function handleReset() {
  await reset();
}

onMounted(() => {
  load();
});
</script>

<template>
  <div class="p-6 space-y-6">
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold">设置</h1>
        <p class="text-muted-foreground">应用设置与配置</p>
      </div>
      <div class="flex gap-2">
        <Button variant="outline" :disabled="loading" @click="load">
          <RefreshCw class="h-4 w-4 mr-2" />
          刷新
        </Button>
        <Button variant="outline" :disabled="saving" @click="handleReset">
          <RotateCcw class="h-4 w-4 mr-2" />
          恢复默认
        </Button>
        <Button :disabled="saving || !settings" @click="handleSave">
          <Save class="h-4 w-4 mr-2" />
          保存设置
        </Button>
      </div>
    </div>

    <div v-if="loading" class="flex items-center justify-center py-12">
      <div class="text-muted-foreground">加载中...</div>
    </div>

    <div v-else-if="settings" class="space-y-6">
      <!-- 开机自启 -->
      <Card>
        <CardContent class="pt-6">
          <div class="flex items-center justify-between">
            <div class="space-y-0.5">
              <Label>开机自启</Label>
              <p class="text-sm text-muted-foreground">本应用开机自启</p>
            </div>
            <Switch v-model:checked="settings.auto_start" />
          </div>
        </CardContent>
      </Card>

      <!-- 远程配置 -->
      <Card>
        <CardHeader>
          <CardTitle>远程配置</CardTitle>
        </CardHeader>
        <CardContent class="space-y-4">
          <div class="flex items-center justify-between">
            <div class="space-y-0.5">
              <Label>启用远程配置</Label>
              <p class="text-sm text-muted-foreground">
                应用启动时会向下面的地址请求配置补丁，获得最新的优化后的github访问体验。<br>
                如果您觉得远程配置有安全风险，请关闭此功能，或删除共享远程配置，仅使用个人远程配置。<br>
                配置优先级：本地修改配置 > 个人远程配置 > 共享远程配置 > 默认配置
              </p>
            </div>
            <Switch v-model:checked="settings.remote_config.enabled" />
          </div>

          <Separator />

          <div class="space-y-2">
            <Label>共享远程配置地址</Label>
            <Input
              v-model="settings.remote_config.url"
              placeholder="https://..."
              :disabled="!settings.remote_config.enabled"
            />
          </div>

          <div class="space-y-2">
            <Label>个人远程配置地址</Label>
            <Input
              v-model="settings.remote_config.personal_url"
              placeholder="https://... (可选)"
              :disabled="!settings.remote_config.enabled"
            />
          </div>

          <div class="space-y-2">
            <Label>重载远程配置</Label>
            <Button
              variant="outline"
              :disabled="!settings.remote_config.enabled"
            >
              <RefreshCw class="h-4 w-4 mr-2" />
              重载远程配置
            </Button>
            <p class="text-sm text-muted-foreground">
              注意，部分远程配置文件所在站点，修改内容后可能需要等待一段时间才能生效。<br>
              如果重载远程配置后发现下载的还是修改前的内容，请稍等片刻再重试。
            </p>
          </div>
        </CardContent>
      </Card>

      <!-- 主题设置 -->
      <Card>
        <CardContent class="pt-6 space-y-4">
          <div class="space-y-2">
            <Label>主题设置</Label>
            <Select v-model="settings.theme">
              <SelectTrigger class="w-48">
                <SelectValue placeholder="选择主题" />
              </SelectTrigger>
              <SelectContent>
                <SelectItem v-for="option in themeOptions" :key="option.value" :value="option.value">
                  {{ option.label }}
                </SelectItem>
              </SelectContent>
            </Select>
          </div>

          <Separator />

          <div class="space-y-2">
            <Label>首页提示</Label>
            <RadioGroup
              :model-value="String(settings.show_shutdown_tip)"
              @update:model-value="settings.show_shutdown_tip = $event === 'true'"
              class="flex gap-2"
            >
              <RadioGroupItem value="true">显示</RadioGroupItem>
              <RadioGroupItem value="false">隐藏</RadioGroupItem>
            </RadioGroup>
            <p class="text-sm text-muted-foreground">是否显示首页的警告提示</p>
          </div>

          <Separator />

          <div class="space-y-2">
            <Label>关闭策略</Label>
            <RadioGroup
              :model-value="String(settings.close_strategy)"
              @update:model-value="settings.close_strategy = Number($event)"
              class="flex gap-2"
            >
              <RadioGroupItem v-for="option in closeStrategyOptions" :key="option.value" :value="option.value">
                {{ option.label }}
              </RadioGroupItem>
            </RadioGroup>
            <p class="text-sm text-muted-foreground">点击窗口右上角关闭按钮的效果</p>
          </div>
        </CardContent>
      </Card>

      <!-- 快捷键与窗口 -->
      <Card>
        <CardContent class="pt-6 space-y-4">
          <div class="space-y-2">
            <Label>打开窗口快捷键</Label>
            <Input v-model="settings.show_hide_shortcut" placeholder="例如: Alt + S" />
            <p class="text-sm text-muted-foreground">
              部分快捷键已被占用：<code>F5</code>、<code>F12</code>、<code>Ctrl+F</code>、<code>F3</code>、<code>Shift+F3</code>
            </p>
          </div>

          <Separator />

          <div class="space-y-2">
            <Label>启动时窗口状态</Label>
            <RadioGroup
              :model-value="String(settings.start_show_window)"
              @update:model-value="settings.start_show_window = $event === 'true'"
              class="flex gap-2"
            >
              <RadioGroupItem v-for="option in startShowWindowOptions" :key="option.value" :value="option.value">
                {{ option.label }}
              </RadioGroupItem>
            </RadioGroup>
            <p class="text-sm text-muted-foreground">
              启动软件时，是否打开窗口。提示：如果设置为隐藏窗口，可点击系统托盘小图标打开窗口。
            </p>
          </div>

          <Separator />

          <div class="space-y-2">
            <Label>启动时窗口大小</Label>
            <div class="flex items-center gap-2">
              <NumberField v-model="settings.window_size.width" :min="600" :max="2400" :step="50">
                <NumberFieldContent>
                  <NumberFieldDecrement />
                  <NumberFieldInput class="w-20 text-center" />
                  <NumberFieldIncrement />
                </NumberFieldContent>
              </NumberField>
              <span class="text-muted-foreground">×</span>
              <NumberField v-model="settings.window_size.height" :min="500" :max="2000" :step="50">
                <NumberFieldContent>
                  <NumberFieldDecrement />
                  <NumberFieldInput class="w-20 text-center" />
                  <NumberFieldIncrement />
                </NumberFieldContent>
              </NumberField>
            </div>
          </div>
        </CardContent>
      </Card>

      <!-- 更新设置 -->
      <Card>
        <CardContent class="pt-6 space-y-4">
          <div class="space-y-2">
            <Label>自动检查更新</Label>
            <RadioGroup
              :model-value="String(settings.auto_checked)"
              @update:model-value="settings.auto_checked = $event === 'true'"
              class="flex gap-2"
            >
              <RadioGroupItem v-for="option in autoCheckedOptions" :key="option.value" :value="option.value">
                {{ option.label }}
              </RadioGroupItem>
            </RadioGroup>
            <p class="text-sm text-muted-foreground">
              开启自动检查更新后，每次应用启动时会检查一次更新，如有新版本，则会弹出提示。
            </p>
          </div>

          <Separator />

          <div class="space-y-2">
            <Label>忽略预发布版本</Label>
            <RadioGroup
              :model-value="String(settings.skip_pre_release)"
              @update:model-value="settings.skip_pre_release = $event === 'true'"
              class="flex gap-2"
            >
              <RadioGroupItem v-for="option in skipPreReleaseOptions" :key="option.value" :value="option.value">
                {{ option.label }}
              </RadioGroupItem>
            </RadioGroup>
            <p class="text-sm text-muted-foreground">
              预发布版本号为带有 "-" 的版本。注：该配置只对当前版本为正式版本时有效。
            </p>
          </div>
        </CardContent>
      </Card>

      <!-- 日志设置 -->
      <Card>
        <CardHeader>
          <CardTitle>日志设置</CardTitle>
        </CardHeader>
        <CardContent class="space-y-4">
          <div class="space-y-2">
            <Label>日志文件保存目录</Label>
            <Input v-model="settings.log.file_save_path" placeholder="日志保存路径" />
            <p class="text-sm text-muted-foreground">
              修改后，重启DS才生效！<br>
              注意：原目录中的文件不会自动转移到新的目录，请自行转移或删除。
            </p>
          </div>

          <Separator />

          <div class="space-y-2">
            <Label>最大日志文件大小</Label>
            <div class="flex items-center gap-2">
              <NumberField v-model="settings.log.max_file_size" :min="0" :step="1">
                <NumberFieldContent>
                  <NumberFieldDecrement />
                  <NumberFieldInput class="w-20 text-center" />
                  <NumberFieldIncrement />
                </NumberFieldContent>
              </NumberField>
              <Select v-model="settings.log.max_file_size_unit">
                <SelectTrigger class="w-24">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="GB">GB</SelectItem>
                  <SelectItem value="MB">MB</SelectItem>
                </SelectContent>
              </Select>
            </div>
            <p class="text-sm text-muted-foreground">
              修改后，重启DS才生效！<br>
              单个日志文件的大小限制，达到限制时会执行备份和清理程序；配置为0时，表示不限制大小。
            </p>
          </div>

          <Separator />

          <div class="space-y-2">
            <Label>保留日志文件数</Label>
            <NumberField v-model="settings.log.keep_file_count" :min="0" :step="1">
              <NumberFieldContent>
                <NumberFieldDecrement />
                <NumberFieldInput class="w-20 text-center" />
                <NumberFieldIncrement />
              </NumberFieldContent>
            </NumberField>
            <p class="text-sm text-muted-foreground">
              修改后，重启DS才生效，隔天或达到日志文件大小限制时，才会触发清理程序！
            </p>
          </div>
        </CardContent>
      </Card>
    </div>
  </div>
</template>
