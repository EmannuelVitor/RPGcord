package app.cantinho

import org.json.JSONObject

/** O Rust chama `changed()` quando algo muda, de qualquer thread. */
fun interface CoreListener {
    fun changed()
}

/** O núcleo Rust. Devolve JSON: `{"ok": ...}` ou `{"err": "codigo"}`; só `image`, bytes. */
object Core {
    init {
        System.loadLibrary("cantinho_android")
    }

    /** Os pedidos da conta: open, state, begin, finish, cancel, resume, sign_out, delete, redeem, new_invite, people, allow, deny. Os de rede demoram. */
    @JvmStatic external fun account(action: String, arg: String): String
    /** A conta: sync, send, download, resolve, delete; e a mesa pela internet: open_online, invite, join_online, reconnect_online, remove, block, blocked, unblock. Demoram: usam a rede. */
    @JvmStatic external fun cloud(action: String, campaign: String, arg: String): String
    @JvmStatic external fun open(dir: String, listener: CoreListener): String
    @JvmStatic external fun close()
    @JvmStatic external fun state(selected: String?): String
    @JvmStatic external fun catalog(): String
    @JvmStatic external fun setName(name: String): String
    @JvmStatic external fun createCampaign(name: String, description: String): String
    @JvmStatic external fun execute(campaign: String, command: String): String
    @JvmStatic external fun saveNote(campaign: String, note: String): String
    @JvmStatic external fun openNetwork(campaign: String): String
    @JvmStatic external fun forgetPort(campaign: String): String
    @JvmStatic external fun join(code: String): String
    @JvmStatic external fun reconnect(campaign: String): String
    @JvmStatic external fun disconnect(): String
    @JvmStatic external fun accept(player: String): String
    @JvmStatic external fun reject(player: String): String
    /** Pode esperar uns segundos o mestre confirmar. */
    @JvmStatic external fun leave(campaign: String): String
    /** Apaga deste aparelho uma campanha minha (ou um arquivo estragado). */
    @JvmStatic external fun delete(campaign: String): String
    /** Em `ok`, o texto do arquivo. */
    @JvmStatic external fun backup(campaign: String): String
    @JvmStatic external fun templateFile(campaign: String): String
    @JvmStatic external fun restore(copy: ByteArray, replace: Boolean): String
    /** `webp` já reduzido; em `ok`, a referência para pôr num comando. */
    @JvmStatic external fun addImage(webp: ByteArray, width: Int, height: Int): String
    /** Vazio enquanto a imagem não chegou a este aparelho. */
    @JvmStatic external fun image(hash: String): ByteArray
}

/** Código de erro do núcleo, o mesmo que a tela do PC recebe. */
class CoreException(val code: String) : Exception(code)

/** O conteúdo de `ok`, ou [CoreException] com o código de `err`. */
fun unwrap(reply: String): Any {
    val json = JSONObject(reply)
    if (json.has("err")) throw CoreException(json.getString("err"))
    return json.get("ok")
}
