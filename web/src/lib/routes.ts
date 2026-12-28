import type { Component } from "svelte";
import {
  LayoutDashboard,
  Server,
  Network,
  Zap,
  Settings2,
  Users,
  Settings,
} from "@lucide/svelte";

import Dashboard from "@/pages/Dashboard.svelte";
import Services from "@/pages/Services.svelte";
import Networks from "@/pages/Networks.svelte";
import Devices from "@/pages/Devices.svelte";
import DeviceDetails from "@/pages/DeviceDetails.svelte";
import UsersPage from "@/pages/Users.svelte";
import Integrations from "@/pages/Integrations.svelte";
import SettingsPage from "@/pages/Settings.svelte";
import Login from "@/pages/Login.svelte";
import AuthCallback from "@/pages/AuthCallback.svelte";
import EmbedServices from "@/pages/EmbedServices.svelte";

export type NavGroupLabel =
  "Overview" | "Infrastructure" | "Operations" | "Management";

export interface RouteDefinition {
  path: string;
  name: string;
  component: Component;
  icon?: typeof LayoutDashboard;
  group?: NavGroupLabel;
  adminOnly?: boolean;
  hidden?: boolean;
}

export const routes: RouteDefinition[] = [
  {
    path: "/dashboard",
    name: "Dashboard",
    component: Dashboard,
    icon: LayoutDashboard,
    group: "Overview",
    adminOnly: false,
  },
  {
    path: "/devices",
    name: "Devices",
    component: Devices,
    icon: Server,
    group: "Infrastructure",
    adminOnly: true,
  },
  {
    path: "/devices/:id",
    name: "Device Details",
    component: DeviceDetails,
    adminOnly: true,
    hidden: true,
  },
  {
    path: "/networks",
    name: "Networks",
    component: Networks,
    icon: Network,
    group: "Infrastructure",
    adminOnly: true,
  },
  {
    path: "/services",
    name: "Services",
    component: Services,
    icon: Zap,
    group: "Operations",
    adminOnly: true,
  },
  {
    path: "/integrations",
    name: "Integrations",
    component: Integrations,
    icon: Settings2,
    group: "Operations",
    adminOnly: true,
  },
  {
    path: "/users",
    name: "Users",
    component: UsersPage,
    icon: Users,
    group: "Management",
    adminOnly: true,
  },
  {
    path: "/settings",
    name: "Settings",
    component: SettingsPage,
    icon: Settings,
    group: "Management",
    adminOnly: true,
  },
  { path: "/login", name: "Sign In", component: Login, hidden: true },
  {
    path: "/auth/callback",
    name: "Authenticating",
    component: AuthCallback,
    hidden: true,
  },
  {
    path: "/embed/services",
    name: "Embed Services",
    component: EmbedServices,
    hidden: true,
  },
];

export interface NavGroup {
  label: NavGroupLabel;
  items: {
    name: string;
    href: string;
    icon: typeof LayoutDashboard;
    adminOnly: boolean;
  }[];
}

export const navGroups: NavGroup[] = (
  ["Overview", "Infrastructure", "Operations", "Management"] as const
).map((label) => ({
  label,
  items: routes
    .filter((r) => r.group === label && !r.hidden && r.icon)
    .map((r) => ({
      name: r.name,
      href: r.path,
      icon: r.icon!,
      adminOnly: !!r.adminOnly,
    })),
}));

export function getRouteTitle(pathname: string): string {
  if (pathname.startsWith("/devices/")) return "Device Details";
  const match = routes.find((r) => r.path === pathname);
  return match?.name ?? "NetWeave";
}
