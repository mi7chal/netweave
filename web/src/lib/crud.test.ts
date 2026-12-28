import { describe, expect, it, vi } from "vitest";
import { createCrudState } from "./crud.svelte";
import type { Resource } from "./api.svelte";

describe("createCrudState", () => {
  interface Item {
    id: string;
    name: string;
    tag: string;
  }

  function mockResource(data: Item[]): Resource<Item[]> {
    return {
      data,
      loading: false,
      error: null,
      reload: vi.fn(),
      stopPolling: vi.fn(),
    };
  }

  it("filters items by search query", () => {
    const items: Item[] = [
      { id: "1", name: "Router", tag: "network" },
      { id: "2", name: "Server", tag: "compute" },
    ];
    const resource = mockResource(items);

    const crud = createCrudState<Item>({
      resource,
      searchFilter: (item, q) =>
        item.name.toLowerCase().includes(q) ||
        item.tag.toLowerCase().includes(q),
      deleteEndpoint: (item) => `/api/items/${item.id}`,
    });

    expect(crud.items.length).toBe(2);

    crud.searchTerm = "route";
    expect(crud.items.length).toBe(1);
    expect(crud.items[0].name).toBe("Router");

    crud.searchTerm = "compute";
    expect(crud.items.length).toBe(1);
    expect(crud.items[0].name).toBe("Server");
  });

  it("manages modal state lifecycle", () => {
    const resource = mockResource([]);
    const crud = createCrudState<Item>({
      resource,
      searchFilter: () => true,
      deleteEndpoint: (item) => `/api/items/${item.id}`,
    });

    expect(crud.isCreateModalOpen).toBe(false);
    crud.openCreate();
    expect(crud.isCreateModalOpen).toBe(true);

    crud.deleteItem = { id: "1", name: "Test", tag: "t" };
    expect(crud.deleteItem).not.toBeNull();

    crud.closeModals();
    expect(crud.isCreateModalOpen).toBe(false);
    expect(crud.deleteItem).toBeNull();
  });
});
