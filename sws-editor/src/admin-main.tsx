import { avvia } from "@/avvio";
import { addIdeFonts } from "@/ui/fontIde";
import { App } from "./App";

// The IDE typeface (not on the viewer of the panel): see ui/fontIde.ts.
addIdeFonts();
void avvia(App, { apiLocale: true });
