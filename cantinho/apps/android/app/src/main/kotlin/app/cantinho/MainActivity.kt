package app.cantinho

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.viewModels
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

class MainActivity : ComponentActivity() {
    private val model: CantinhoViewModel by viewModels()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            CantinhoTheme {
                val home by model.home.collectAsState()
                val error by model.error.collectAsState()
                val opened by model.opened.collectAsState()
                val joining by model.joining.collectAsState()
                val replacing by model.replacing.collectAsState()
                // a ação que espera a pessoa aceitar fechar a conexão aberta
                var switching by remember { mutableStateOf<(() -> Unit)?>(null) }
                val guard: Guard = { action -> if (home?.net != null) switching = action else action() }
                val map = opened
                BackHandler(map != null) { model.select(null) }
                // o mapa usa a tela toda
                Column(Modifier.fillMaxSize().safeDrawingPadding().padding(if (map == null) 16.dp else 0.dp)) {
                    error?.let {
                        // tocar dispensa o aviso
                        Text(message(it), Modifier.fillMaxWidth().clickable(onClick = model::clearError).padding(8.dp), color = MaterialTheme.colorScheme.error)
                    }
                    val current = home
                    val item = current?.campaigns?.find { it.id == map?.campaign }
                    when {
                        current == null -> Text("Abrindo a mesa...")
                        current.name == null -> NameStep(model::setName)
                        joining -> Joining(current.net, model::cancelJoining)
                        map != null && item != null -> MapScreen(
                            map.board,
                            map.reading,
                            title = title(item, current.net),
                            requests = (netOf(current.net, item) as? Net.Master)?.waiting?.size ?: 0,
                            onBack = { model.select(null) },
                            onMove = { id, to, done -> model.moveToken(map.campaign, id, to, done) },
                            editNote = { change, done -> model.editNote(map.campaign, change, done) },
                            onImage = { from -> model.setMapImage(map.campaign, from) },
                            table = { TableScreen(current, item, map.board?.members.orEmpty(), error == "busy", model::ask, guard, model::export) },
                        )
                        else -> Campaigns(
                            current,
                            onOpen = { target ->
                                model.select(target.id)
                                if (!target.gm && target.hasCode && current.net?.campaign != target.id) {
                                    guard { model.ask { Core.reconnect(target.id) } }
                                }
                            },
                            onCreate = model::createCampaign,
                            onJoin = { code -> guard { model.join(code) } },
                            onLeave = model::leave,
                            onDelete = { id -> model.ask { Core.delete(id) } },
                            onRestore = model::restore,
                            export = model::export,
                        )
                    }
                }
                if (replacing != null) {
                    Confirm("Substituir a campanha?", "Substituir", model::confirmRestore, model::cancelRestore) {
                        Text("Essa campanha já existe neste aparelho. O que há nela será trocado pelo conteúdo da cópia.")
                    }
                }
                switching?.let { action ->
                    Confirm("Trocar de mesa?", "Trocar", action, { switching = null }) {
                        Text("A conexão com a mesa aberta agora será fechada.")
                    }
                }
            }
        }
    }
}
