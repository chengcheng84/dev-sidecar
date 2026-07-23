import { ref } from "vue";
import { getSettings, saveSettings, resetSettings, type AppSettings } from "./api";

const settings = ref<AppSettings | null>(null);
const loading = ref(false);
const saving = ref(false);

export function useSettings() {
  async function load() {
    loading.value = true;
    try {
      settings.value = await getSettings();
    } finally {
      loading.value = false;
    }
  }

  async function save() {
    if (!settings.value) return;
    saving.value = true;
    try {
      await saveSettings(settings.value);
    } finally {
      saving.value = false;
    }
  }

  async function reset() {
    saving.value = true;
    try {
      settings.value = await resetSettings();
    } finally {
      saving.value = false;
    }
  }

  return {
    settings,
    loading,
    saving,
    load,
    save,
    reset,
  };
}
