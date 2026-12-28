import { describe, expect, it, vi } from "vitest";
import { render, screen, fireEvent, waitFor } from "@testing-library/svelte";
import SchemaModal from "./SchemaModal.svelte";

describe("SchemaModal.svelte", () => {
  it("associates labels with inputs and applies select and toggle defaults", () => {
    render(SchemaModal, {
      props: {
        open: true,
        title: "Create User",
        fields: [
          { key: "email", label: "Email", type: "email", required: true },
          {
            key: "role",
            label: "Role",
            type: "select",
            options: [
              { value: "VIEWER", label: "Viewer" },
              { value: "ADMIN", label: "Admin" },
            ],
          },
          {
            key: "is_active",
            label: "Active",
            type: "toggle",
            defaultValue: true,
          },
        ],
        onsubmit: vi.fn(),
      },
    });

    const emailInput = screen.getByLabelText(/Email/i) as HTMLInputElement;
    expect(emailInput.type).toBe("email");

    const roleSelect = screen.getByLabelText(/Role/i) as HTMLSelectElement;
    expect(roleSelect.value).toBe("VIEWER");

    const toggle = screen.getByRole("switch");
    expect(toggle).toHaveAttribute("aria-checked", "true");
  });

  it("keeps modal open when onsubmit rejects without unhandled rejection", async () => {
    const onclose = vi.fn();
    const onsubmit = vi.fn().mockRejectedValue(new Error("Validation failed"));

    render(SchemaModal, {
      props: {
        open: true,
        title: "Create Device",
        submitLabel: "Save",
        fields: [{ key: "hostname", label: "Hostname", required: true }],
        onsubmit,
        onclose,
      },
    });

    const input = screen.getByLabelText(/Hostname/i);
    await fireEvent.input(input, { target: { value: "bad host" } });
    await fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => expect(onsubmit).toHaveBeenCalledTimes(1));
    expect(onclose).not.toHaveBeenCalled();
    expect(screen.getByText("Create Device")).toBeInTheDocument();
  });
});
