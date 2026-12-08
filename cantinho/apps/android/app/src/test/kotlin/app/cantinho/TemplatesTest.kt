package app.cantinho

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test

class TemplatesTest {
    @Test
    fun readsThePresetsOfTheCatalog() {
        val catalog = JSONObject("""{"dice":[20],"presets":[{"id":"dnd-5e","name":"D&D 5e","description":"Clássico"}]}""")
        assertEquals(listOf(Preset("dnd-5e", "D&D 5e", "Clássico")), parsePresets(catalog))
    }

    @Test
    fun readsTheSystemInUse() {
        val view = JSONObject("""{"you":"eu","gm":"eu","template":{"name":"Ficha","systemId":"dnd-5e","systemName":"D&D 5e","fields":[]}}""")
        val sheets = parseSheets(JSONObject(), view)
        assertEquals("dnd-5e" to "D&D 5e", sheets.systemId to sheets.systemName)
    }

    @Test
    fun buildsTheCommands() {
        val preset = applyPreset("dnd-5e")
        assertEquals("apply_preset" to "dnd-5e", preset.getString("type") to preset.getString("preset"))
        // o arquivo vai inteiro: quem interpreta é o núcleo
        val file = """{"name":"Minha","fields":[{"id":"a"}],"outro":1}"""
        val imported = importTemplate(file.toByteArray())
        assertEquals("set_template", imported.getString("type"))
        assertEquals(JSONObject(file).toString(), imported.getJSONObject("template").toString())
    }

    @Test
    fun refusesWhatIsNotJson() {
        val error = assertThrows(CoreException::class.java) { importTemplate("não é um modelo".toByteArray()) }
        assertEquals("invalid", error.code)
    }
}
