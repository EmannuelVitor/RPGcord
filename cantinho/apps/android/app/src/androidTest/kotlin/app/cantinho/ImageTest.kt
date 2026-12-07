package app.cantinho

import android.graphics.Bitmap
import android.media.ExifInterface
import android.net.Uri
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import java.io.File

class ImageTest {
    // a Activity abre o núcleo, que guarda a imagem
    @get:Rule
    val screen = createAndroidComposeRule<MainActivity>()

    @Test
    fun aRotatedPhotoIsStoredUpright() {
        val file = File(screen.activity.cacheDir, "deitada.jpg")
        file.outputStream().use { Bitmap.createBitmap(40, 20, Bitmap.Config.ARGB_8888).compress(Bitmap.CompressFormat.JPEG, 90, it) }
        ExifInterface(file.path).apply {
            setAttribute(ExifInterface.TAG_ORIENTATION, ExifInterface.ORIENTATION_ROTATE_90.toString())
            saveAttributes()
        }
        var stored: JSONObject? = null
        // o núcleo abre em segundo plano
        screen.waitUntil(10_000) {
            stored = runCatching { screen.activity.contentResolver.upload(Uri.fromFile(file)) }.getOrNull()
            stored != null
        }
        assertEquals(20 to 40, stored!!.getInt("width") to stored!!.getInt("height"))
    }
}
