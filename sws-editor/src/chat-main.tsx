// Entry point della finestra staccata della chat.
//
// Gemello di `log-main.tsx`, e l'ordine delle chiamate conta: vedi il commento
// su `setForceLocalApi`.

import { avvia } from "@/avvio";
import { addIdeFonts } from "@/ui/fontIde";
import { ChatWindow } from "@/components/ChatWindow";

// The IDE typeface (not on the viewer of the panel): see ui/fontIde.ts.
addIdeFonts();
void avvia(ChatWindow, { apiLocale: true });
