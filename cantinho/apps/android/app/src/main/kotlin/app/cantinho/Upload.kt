package app.cantinho

import android.content.ContentResolver
import android.graphics.Bitmap
import android.graphics.ImageDecoder
import android.net.Uri
import android.os.Build
import org.json.JSONObject
import java.io.ByteArrayOutputStream
import java.io.IOException
import kotlin.math.roundToInt

// A imagem escolhida é reduzida para WebP antes de ir ao Rust, como em apps/desktop/src/core (image.ts, fit.ts).

private class Option(val side: Int, val quality: Int)

/** Da melhor para a menor; quem diz se cabe é o Rust. */
private val options = listOf(Option(4096, 85), Option(4096, 70), Option(3072, 70), Option(2048, 70))

/** As medidas com o lado maior em até `side`, sem ampliar. */
fun fitted(width: Int, height: Int, side: Int): Pair<Int, Int> {
    val scale = minOf(1f, side.toFloat() / maxOf(width, height))
    return maxOf(1, (width * scale).roundToInt()) to maxOf(1, (height * scale).roundToInt())
}

/** Tenta cada opção em ordem enquanto o Rust responder que não cabe. */
fun <O, R> firstThatFits(options: List<O>, attempt: (O) -> R): R {
    for (option in options) {
        try {
            return attempt(option)
        } catch (e: CoreException) {
            if (e.code != "full") throw e
        }
    }
    throw CoreException("image_full")
}

private fun ContentResolver.decode(from: Uri): Bitmap = try {
    // já decodifica no tamanho máximo (uma foto grande não cabe inteira na memória) e em pé
    ImageDecoder.decodeBitmap(ImageDecoder.createSource(this, from)) { decoder, info, _ ->
        val (width, height) = fitted(info.size.width, info.size.height, options.first().side)
        decoder.setTargetSize(width, height)
        decoder.allocator = ImageDecoder.ALLOCATOR_SOFTWARE
    }
} catch (e: IOException) {
    throw CoreException("invalid")
} catch (e: SecurityException) {
    throw CoreException("storage")
}

@Suppress("DEPRECATION") // antes do Android 11 só há WEBP, com perdas abaixo de 100
private val webp =
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) Bitmap.CompressFormat.WEBP_LOSSY else Bitmap.CompressFormat.WEBP

/** Guarda a imagem no Rust e devolve a referência para pôr num comando. Demora: chamar fora da tela. */
fun ContentResolver.upload(from: Uri): JSONObject {
    val full = decode(from)
    return firstThatFits(options) { option ->
        val (width, height) = fitted(full.width, full.height, option.side)
        val scaled = Bitmap.createScaledBitmap(full, width, height, true)
        val bytes = ByteArrayOutputStream().also { scaled.compress(webp, option.quality, it) }.toByteArray()
        unwrap(Core.addImage(bytes, width, height)) as JSONObject
    }
}
