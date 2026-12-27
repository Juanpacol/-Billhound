import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [react()],
  // AWS accepts calls and logins only from this port.
  server: { port: 5173, strictPort: true },
});
