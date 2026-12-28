<script lang="ts">
  /* eslint-disable @typescript-eslint/no-explicit-any */
  import FormModal from "@/components/ui/FormModal.svelte";
  import Label from "@/components/ui/Label.svelte";
  import Input from "@/components/ui/Input.svelte";
  import Select from "@/components/ui/Select.svelte";
  import Switch from "@/components/ui/Switch.svelte";
  import Textarea from "@/components/ui/Textarea.svelte";
  import type { Snippet } from "svelte";

  export interface SchemaField {
    key: string;
    label: string;
    type?:
      | "text"
      | "email"
      | "number"
      | "select"
      | "toggle"
      | "password"
      | "textarea"
      | "custom";
    defaultValue?: any;
    placeholder?: string;
    required?: boolean;
    pattern?: string;
    mono?: boolean;
    colSpan?: 1 | 2;
    min?: number;
    max?: number;
    step?: number;
    options?: { value: string | number; label: string }[];
    description?: string;
    showWhen?: (values: Record<string, any>, isEdit: boolean) => boolean;
  }

  interface Props {
    open: boolean;
    title?: string;
    description?: string;
    submitLabel?: string;
    fields: SchemaField[];
    initialData?: Record<string, any> | null;
    onsubmit: (values: Record<string, any>) => Promise<void> | void;
    onclose?: () => void;
    customField?: Snippet<[field: SchemaField, values: Record<string, any>]>;
  }

  let {
    open = $bindable(false),
    title,
    description,
    submitLabel,
    fields,
    initialData,
    onsubmit,
    onclose,
    customField,
  }: Props = $props();

  let formValues = $state<Record<string, any>>({});
  let isSubmitting = $state(false);

  const isEdit = $derived(Boolean(initialData && initialData.id));
  const modalTitle = $derived(title || (isEdit ? "Edit Record" : "Add Record"));
  const modalSubmitLabel = $derived(
    submitLabel || (isEdit ? "Save Changes" : "Create")
  );

  function defaultForField(f: SchemaField) {
    if (f.defaultValue !== undefined) return f.defaultValue;
    if (f.type === "toggle") return false;
    if (f.type === "select") return f.options?.[0]?.value ?? "";
    return "";
  }

  $effect.pre(() => {
    if (open) {
      const vals: Record<string, any> = {};
      for (const f of fields) {
        if (initialData && f.key in initialData) {
          vals[f.key] = initialData[f.key] ?? defaultForField(f);
        } else {
          vals[f.key] = defaultForField(f);
        }
      }
      formValues = vals;
      isSubmitting = false;
    }
  });

  async function handleSubmit() {
    isSubmitting = true;
    try {
      await onsubmit(formValues);
      onclose?.();
    } catch {
      // Keep modal open so the user can correct errors; caller/fetchApi handles feedback.
    } finally {
      isSubmitting = false;
    }
  }
</script>

<FormModal
  bind:open
  title={modalTitle}
  {description}
  submitLabel={modalSubmitLabel}
  {isSubmitting}
  {onclose}
  onsubmit={handleSubmit}
>
  <div class="grid grid-cols-2 gap-3 text-xs">
    {#each fields as f (f.key)}
      {#if !f.showWhen || f.showWhen(formValues, isEdit)}
        {@const fieldId = `schema-field-${f.key}`}
        <div class={f.colSpan === 1 ? "col-span-1" : "col-span-2"}>
          {#if f.type === "toggle"}
            <div class="flex items-center justify-between pt-1">
              <div>
                <span class="font-medium text-foreground">{f.label}</span>
                {#if f.description}
                  <p class="text-[10px] text-muted-foreground">
                    {f.description}
                  </p>
                {/if}
              </div>
              <Switch bind:checked={formValues[f.key]} />
            </div>
          {:else if f.type === "select"}
            <div class="space-y-1">
              <Label for={fieldId}>
                <span>{f.label} {f.required ? "*" : ""}</span>
              </Label>
              <Select
                id={fieldId}
                required={f.required}
                bind:value={formValues[f.key]}
              >
                {#each f.options || [] as opt (opt.value)}
                  <option value={opt.value}>{opt.label}</option>
                {/each}
              </Select>
            </div>
          {:else if f.type === "textarea"}
            <div class="space-y-1">
              <Label for={fieldId}>
                <span>{f.label} {f.required ? "*" : ""}</span>
              </Label>
              <Textarea
                id={fieldId}
                rows={2}
                required={f.required}
                placeholder={f.placeholder}
                bind:value={formValues[f.key]}
              />
            </div>
          {:else if f.type === "custom"}
            {#if customField}
              {@render customField(f, formValues)}
            {/if}
          {:else}
            <div class="space-y-1">
              <Label for={fieldId}>
                <span>{f.label} {f.required ? "*" : ""}</span>
              </Label>
              <Input
                id={fieldId}
                type={f.type || "text"}
                required={f.required}
                placeholder={f.placeholder}
                pattern={f.pattern}
                min={f.min}
                max={f.max}
                step={f.step}
                class={f.mono ? "font-mono" : ""}
                bind:value={formValues[f.key]}
              />
              {#if f.description}
                <p class="text-[10px] text-muted-foreground">{f.description}</p>
              {/if}
            </div>
          {/if}
        </div>
      {/if}
    {/each}
  </div>
</FormModal>
