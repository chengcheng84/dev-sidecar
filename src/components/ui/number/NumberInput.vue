<script setup lang="ts">
import { computed } from "vue";
import { cn } from "@/lib/utils";

interface Props {
  modelValue?: number;
  min?: number;
  max?: number;
  step?: number;
  disabled?: boolean;
  placeholder?: string;
  class?: string;
}

const props = withDefaults(defineProps<Props>(), {
  modelValue: 0,
  min: -Infinity,
  max: Infinity,
  step: 1,
  disabled: false,
  placeholder: "",
});

const emit = defineEmits<{
  "update:modelValue": [value: number];
}>();

const value = computed({
  get: () => props.modelValue,
  set: (val) => {
    const num = Number(val);
    if (!isNaN(num)) {
      const clamped = Math.min(Math.max(num, props.min), props.max);
      emit("update:modelValue", clamped);
    }
  },
});

function increment() {
  const newVal = Math.min(props.modelValue + props.step, props.max);
  emit("update:modelValue", newVal);
}

function decrement() {
  const newVal = Math.max(props.modelValue - props.step, props.min);
  emit("update:modelValue", newVal);
}
</script>

<template>
  <div :class="cn('flex items-center', props.class)">
    <button
      type="button"
      :disabled="disabled || modelValue <= min"
      class="flex h-9 w-9 items-center justify-center rounded-l-md border border-r-0 bg-muted text-sm font-medium hover:bg-accent hover:text-accent-foreground disabled:cursor-not-allowed disabled:opacity-50"
      @click="decrement"
    >
      -
    </button>
    <input
      type="number"
      :value="modelValue"
      :min="min"
      :max="max"
      :step="step"
      :disabled="disabled"
      :placeholder="placeholder"
      class="h-9 w-16 border bg-transparent px-2 py-1 text-center text-sm focus:outline-none focus:ring-2 focus:ring-ring focus:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-50 [&::-webkit-inner-spin-button]:appearance-none [&::-webkit-outer-spin-button]:appearance-none"
      @input="value = Number(($event.target as HTMLInputElement).value)"
    />
    <button
      type="button"
      :disabled="disabled || modelValue >= max"
      class="flex h-9 w-9 items-center justify-center rounded-r-md border border-l-0 bg-muted text-sm font-medium hover:bg-accent hover:text-accent-foreground disabled:cursor-not-allowed disabled:opacity-50"
      @click="increment"
    >
      +
    </button>
  </div>
</template>
