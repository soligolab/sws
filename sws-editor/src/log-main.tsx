// Entry point della finestra staccata dei log.
//
// Gemello di `admin-main.tsx`, e l'ordine delle chiamate conta: vedi il
// commento su `setForceLocalApi`.

import { avvia } from "@/avvio";
import { addIdeFonts } from "@/ui/fontIde";
import { LogWindow } from "@/components/LogWindow";

// The IDE typeface (not on the viewer of the panel): see ui/fontIde.ts.
addIdeFonts();
void avvia(LogWindow, { apiLocale: true });
