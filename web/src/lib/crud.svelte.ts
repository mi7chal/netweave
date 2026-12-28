import type { Resource } from "./api.svelte";
import { fetchApi } from "./api.svelte";
import { toast } from "svelte-sonner";

export interface CrudStateOptions<T> {
  resource: Resource<T[]>;
  searchFilter: (item: T, query: string) => boolean;
  deleteEndpoint: (item: T) => string;
  itemNoun?: string;
  deleteMessage?: (item: T) => string;
  beforeDelete?: (item: T) => boolean | Promise<boolean>;
  sort?: (items: T[]) => T[];
}

export function createCrudState<T extends { id: string }>(
  options: CrudStateOptions<T>
) {
  let searchTerm = $state("");
  let isCreateModalOpen = $state(false);
  let editItem = $state<T | null>(null);
  let deleteItem = $state<T | null>(null);
  let isDeleting = $state(false);

  const noun = options.itemNoun || "Item";
  const rawItems = $derived(options.resource.data || []);

  const filteredItems = $derived.by(() => {
    let list = rawItems;
    const q = searchTerm.trim().toLowerCase();
    if (q) {
      list = list.filter((item) => options.searchFilter(item, q));
    }
    return options.sort ? options.sort(list) : list;
  });

  const isModalOpen = $derived(isCreateModalOpen || !!editItem);

  const deleteDescription = $derived.by(() => {
    if (!deleteItem) return "";
    if (options.deleteMessage) return options.deleteMessage(deleteItem);
    const itemRecord = deleteItem as Record<string, unknown>;
    const itemName =
      (typeof itemRecord.name === "string" && itemRecord.name) ||
      (typeof itemRecord.hostname === "string" && itemRecord.hostname) ||
      (typeof itemRecord.username === "string" && itemRecord.username);
    return itemName
      ? `This will permanently delete ${itemName} and associated records.`
      : `This will permanently delete this ${noun.toLowerCase()}.`;
  });

  async function handleDeleteConfirm() {
    if (!deleteItem) return;

    if (options.beforeDelete) {
      const allowed = await options.beforeDelete(deleteItem);
      if (!allowed) {
        deleteItem = null;
        return;
      }
    }

    isDeleting = true;
    try {
      await fetchApi(options.deleteEndpoint(deleteItem), { method: "DELETE" });
      toast.success(`${noun} deleted successfully`);
      deleteItem = null;
      options.resource.reload();
    } catch {
      // toast is already handled inside fetchApi
    } finally {
      isDeleting = false;
    }
  }

  return {
    get searchTerm() {
      return searchTerm;
    },
    set searchTerm(v: string) {
      searchTerm = v;
    },
    get isCreateModalOpen() {
      return isCreateModalOpen;
    },
    set isCreateModalOpen(v: boolean) {
      isCreateModalOpen = v;
    },
    get editItem() {
      return editItem;
    },
    set editItem(v: T | null) {
      editItem = v;
    },
    get deleteItem() {
      return deleteItem;
    },
    set deleteItem(v: T | null) {
      deleteItem = v;
    },
    get isDeleting() {
      return isDeleting;
    },
    get isModalOpen() {
      return isModalOpen;
    },
    get rawItems() {
      return rawItems;
    },
    get items() {
      return filteredItems;
    },
    get itemNoun() {
      return noun;
    },
    get loading() {
      return options.resource.loading;
    },
    get error() {
      return options.resource.error;
    },
    get isEmpty() {
      return rawItems.length === 0;
    },
    get isZeroMatch() {
      return rawItems.length > 0 && filteredItems.length === 0;
    },
    get deleteDescription() {
      return deleteDescription;
    },
    reload: (silent?: boolean) => options.resource.reload(silent),
    handleDeleteConfirm,
    openCreate: () => {
      isCreateModalOpen = true;
      editItem = null;
    },
    openEdit: (item: T) => {
      editItem = item;
      isCreateModalOpen = false;
    },
    closeModals: () => {
      isCreateModalOpen = false;
      editItem = null;
      deleteItem = null;
    },
  };
}

export type CrudState<T extends { id: string }> = ReturnType<
  typeof createCrudState<T>
>;
export interface CrudViewState {
  searchTerm: string;
  loading: boolean;
  error: Error | null;
  isEmpty: boolean;
  isZeroMatch: boolean;
  isDeleting: boolean;
  itemNoun: string;
  deleteDescription: string;
  deleteItem: unknown;
  openCreate: () => void;
  reload: (silent?: boolean) => Promise<void>;
  closeModals: () => void;
  handleDeleteConfirm: () => Promise<void>;
}
