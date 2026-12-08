package app.cantinho

import org.json.JSONObject

// O diário da campanha: o mestre escreve, todos leem (como apps/desktop/src/prep/JournalPanel.tsx).

fun setJournal(content: String): JSONObject = command("set_journal").put("content", content)
