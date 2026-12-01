import React from "react";
import ReactDOM from "react-dom/client";
import "@fontsource-variable/inter/wght.css";
import "@fontsource-variable/noto-sans-jp/wght.css";
import { App } from "./App";
import { FloatingSummaryWindow } from "./components/FloatingSummaryWindow";
import "./styles.css";

const isFloatingSummary =
  typeof window !== "undefined" &&
  new URLSearchParams(window.location.search).get("window") ===
    "floating-summary";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    {isFloatingSummary ? <FloatingSummaryWindow /> : <App />}
  </React.StrictMode>
);
