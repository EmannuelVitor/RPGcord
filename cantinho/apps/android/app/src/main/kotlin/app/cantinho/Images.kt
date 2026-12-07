package app.cantinho

import android.graphics.BitmapFactory
import android.util.LruCache
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.graphics.asImageBitmap

/** As imagens já decodificadas, por hash: o mesmo hash é sempre a mesma imagem. */
object Images {
    private val cache = object : LruCache<String, ImageBitmap>((Runtime.getRuntime().maxMemory() / 4).toInt()) {
        override fun sizeOf(key: String, value: ImageBitmap) = value.asAndroidBitmap().allocationByteCount
    }

    /** `null` enquanto os bytes não chegaram. Lê do núcleo e decodifica: chamar fora da tela. */
    fun load(hash: String): ImageBitmap? = cache.get(hash) ?: Core.image(hash).let { bytes ->
        BitmapFactory.decodeByteArray(bytes, 0, bytes.size)?.asImageBitmap()?.also { cache.put(hash, it) }
    }
}
