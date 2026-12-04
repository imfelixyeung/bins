import "../css/globals.css";
import { createInertiaApp, router } from "@inertiajs/react";
import RootLayout from "./layouts/root";

void createInertiaApp({
  serverHead: true,
  layout: () => RootLayout,
  progress: {
    color: "#F53003",
  },
});

if (import.meta.env.DEV && typeof document !== "undefined") {
  document.addEventListener("laravel:restarted", (event) => {
    event.preventDefault();
    router.reload();
  });
}
