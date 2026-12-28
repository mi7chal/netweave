<script lang="ts">
  import AppLayout from "@/components/layout/AppLayout.svelte";
  import CrudPage from "@/components/ui/CrudPage.svelte";
  import RowActions from "@/components/ui/RowActions.svelte";
  import SchemaModal from "@/components/ui/SchemaModal.svelte";
  import {
    Table,
    TableHead,
    TableHeadCell,
    TableBody,
    TableBodyRow,
    TableBodyCell,
  } from "@/components/ui/table";
  import Badge from "@/components/ui/Badge.svelte";
  import { createResource, fetchApi } from "@/lib/api.svelte";
  import { createCrudState } from "@/lib/crud.svelte";
  import { UserRole, type User } from "@/lib/types";
  import { cleanString } from "@/lib/utils";
  import { toast } from "svelte-sonner";
  import { Users as UsersIcon, Shield } from "@lucide/svelte";

  const usersResource = createResource<User[]>("/api/users");

  const crud = createCrudState<User>({
    resource: usersResource,
    itemNoun: "User",
    searchFilter: (u, q) =>
      u.username.toLowerCase().includes(q) ||
      u.email.toLowerCase().includes(q) ||
      u.role.toLowerCase().includes(q),
    deleteEndpoint: (u) => `/api/users/${u.id}`,
    beforeDelete: (u) => {
      if (u.role === UserRole.Admin && activeAdminCount <= 1) {
        toast.error("Cannot delete the last remaining active administrator.");
        return false;
      }
      return true;
    },
  });

  const activeAdminCount = $derived(
    crud.rawItems.filter((u) => u.role === UserRole.Admin && u.is_active).length
  );

  async function handleUserSubmit(values: Record<string, unknown>) {
    const isEdit = Boolean(crud.editItem);
    const payload = {
      username: String(values.username || "").trim(),
      email: String(values.email || "").trim(),
      role: (values.role as UserRole) || UserRole.Viewer,
      is_active: Boolean(values.is_active),
      ...(cleanString(values.password)
        ? { password: String(values.password) }
        : {}),
    };
    const url = isEdit ? `/api/users/${crud.editItem!.id}` : "/api/users";
    await fetchApi(url, {
      method: isEdit ? "PUT" : "POST",
      body: JSON.stringify(payload),
    });
    toast.success(
      isEdit ? "User updated successfully" : "User created successfully"
    );
    crud.reload();
  }
</script>

<AppLayout>
  <CrudPage
    title="Users"
    description="Manage user credentials, permissions, and administrative access."
    addLabel="Add User"
    emptyIcon={UsersIcon}
    emptyTitle="No users found"
    emptyDescription="Create your first user account to grant portal access."
    searchPlaceholder="Search users by username, email, role..."
    {crud}
  >
    {#snippet table()}
      <Table hoverable={true} divClass="relative overflow-x-auto">
        <TableHead class="text-xs">
          <TableHeadCell>Username</TableHeadCell>
          <TableHeadCell>Email</TableHeadCell>
          <TableHeadCell>Role</TableHeadCell>
          <TableHeadCell>Status</TableHeadCell>
          <TableHeadCell>Created</TableHeadCell>
          <TableHeadCell class="text-right">Actions</TableHeadCell>
        </TableHead>
        <TableBody class="divide-y divide-border text-xs">
          {#each crud.items as user (user.id)}
            {@const isLastAdmin =
              user.role === UserRole.Admin && activeAdminCount <= 1}
            <TableBodyRow>
              <TableBodyCell>
                <div class="flex items-center gap-2">
                  <div
                    class="flex size-6 items-center justify-center rounded bg-secondary text-xs font-bold uppercase"
                  >
                    {user.username.slice(0, 2)}
                  </div>
                  <span class="font-semibold text-foreground"
                    >{user.username}</span
                  >
                  {#if user.auth_subject_id}
                    <Badge variant="secondary" class="text-[9px]">SSO</Badge>
                  {/if}
                </div>
              </TableBodyCell>
              <TableBodyCell class="font-mono text-muted-foreground"
                >{user.email}</TableBodyCell
              >
              <TableBodyCell>
                <Badge
                  variant={user.role === UserRole.Admin
                    ? "purple"
                    : "secondary"}
                >
                  {#if user.role === UserRole.Admin}<Shield
                      class="mr-1 size-2.5"
                    />{/if}
                  {user.role}
                </Badge>
              </TableBodyCell>
              <TableBodyCell>
                <Badge variant={user.is_active ? "success" : "destructive"}>
                  {user.is_active ? "Active" : "Disabled"}
                </Badge>
              </TableBodyCell>
              <TableBodyCell class="font-mono text-muted-foreground">
                {new Date(user.created_at).toLocaleDateString()}
              </TableBodyCell>
              <TableBodyCell class="text-right">
                <RowActions
                  onedit={() => crud.openEdit(user)}
                  ondelete={isLastAdmin
                    ? undefined
                    : () => (crud.deleteItem = user)}
                />
              </TableBodyCell>
            </TableBodyRow>
          {/each}
        </TableBody>
      </Table>
    {/snippet}

    {#snippet modals()}
      <SchemaModal
        open={crud.isModalOpen}
        title={crud.editItem ? "Edit User" : "Create User"}
        description="Manage user credentials, email, and administrative role."
        initialData={crud.editItem}
        fields={[
          {
            key: "username",
            label: "Username",
            required: true,
            placeholder: "johndoe",
          },
          {
            key: "email",
            label: "Email Address",
            type: "email",
            required: true,
            placeholder: "john@example.com",
          },
          {
            key: "password",
            label: crud.editItem
              ? "Password (Leave blank to keep unchanged)"
              : "Password",
            type: "password",
            required: !crud.editItem,
            placeholder: "••••••••",
          },
          {
            key: "role",
            label: "Role",
            type: "select",
            options: [
              { value: UserRole.Viewer, label: "Viewer (Read-only)" },
              { value: UserRole.Admin, label: "Admin (Full Access)" },
            ],
          },
          {
            key: "is_active",
            label: "Active Account",
            type: "toggle",
            defaultValue: true,
            description: "Allows user authentication",
          },
        ]}
        onsubmit={handleUserSubmit}
        onclose={() => crud.closeModals()}
      />
    {/snippet}
  </CrudPage>
</AppLayout>
