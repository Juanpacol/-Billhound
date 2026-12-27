import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { fakeApi } from "./api/fake.ts";
import { httpApi } from "./api/http.ts";
import { App } from "./app.tsx";

const url: string | undefined = import.meta.env.VITE_API_URL;
const api = url ? httpApi(url) : fakeApi();

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App api={api} />
  </StrictMode>,
);
