package app.cantinho

import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.viewModels
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.lifecycleScope
import androidx.lifecycle.repeatOnLifecycle
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

class MainActivity : ComponentActivity() {
    private val model: CantinhoViewModel by viewModels()
    private val account: AccountViewModel by viewModels()

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        receive(intent)
    }

    override fun onResume() {
        super.onResume()
        // um login que venceu enquanto o app estava atrás
        account.refresh()
    }

    private fun receive(intent: Intent) {
        intent.data?.takeIf { it.scheme == "app.cantinho" }?.let {
            if (it.host == "entrar") model.invitedBy(it.toString()) else account.finish(it.toString())
        }
        intent.data = null
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // numa recriação ou vindo dos Recentes, o intent traz de novo um retorno já usado
        if (savedInstanceState == null && intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY == 0) receive(intent)
        // com o app na frente, confere a nuvem
        lifecycleScope.launch {
            repeatOnLifecycle(Lifecycle.State.RESUMED) {
                while (true) {
                    model.sync()
                    delay(15_000)
                }
            }
        }
        setContent {
            CantinhoTheme {
                val home by model.home.collectAsState()
                val coreError by model.error.collectAsState()
                val accountError by account.error.collectAsState()
                val error = coreError ?: accountError
                val signed by account.state.collectAsState()
                var skipped by rememberSaveable { mutableStateOf(false) }
                val opened by model.opened.collectAsState()
                val joining by model.joining.collectAsState()
                val replacing by model.replacing.collectAsState()
                val guard: Guard = { action -> if (home?.net != null) model.switching = action else action() }
                val map = opened
                BackHandler(map != null) { model.select(null) }
                // o mapa usa a tela toda; as outras telas não se esticam pela largura do tablet
                val width = if (map == null && isTablet()) Modifier.widthIn(max = 640.dp) else Modifier
                Box(Modifier.fillMaxSize().safeDrawingPadding(), contentAlignment = Alignment.TopCenter) {
                    Column(
                        width.fillMaxSize().padding(if (map == null) 16.dp else 0.dp),
                        verticalArrangement = Arrangement.spacedBy(if (map == null) 8.dp else 0.dp),
                    ) {
                        error?.let {
                            // tocar dispensa o aviso
                            Surface(
                                Modifier.fillMaxWidth().clickable {
                                    model.clearError()
                                    account.clearError()
                                },
                                shape = MaterialTheme.shapes.medium,
                                color = MaterialTheme.colorScheme.surfaceContainer,
                                border = BorderStroke(1.dp, MaterialTheme.colorScheme.error),
                            ) {
                                Text(message(it), Modifier.padding(12.dp), color = MaterialTheme.colorScheme.error)
                            }
                        }
                        val current = home
                        val item = current?.campaigns?.find { it.id == map?.campaign }
                        when {
                            current == null -> Text("Abrindo a mesa...")
                            current.name == null -> when {
                                signed is AccountState.Waiting || (signed is AccountState.SignedOut && !skipped) ->
                                    SignInStep(signed, account::signIn, account::cancel) { skipped = true }
                                else -> NameStep((signed as? AccountState.SignedIn)?.name.orEmpty(), model::setName)
                            }
                            joining -> Joining(current.net, model::cancelJoining)
                            map != null && item != null -> MapScreen(
                                map.board,
                                map.reading,
                                title = title(item, current.net),
                                requests = (netOf(current.net, item) as? Net.Master)?.waiting?.size ?: 0,
                                onBack = { model.select(null) },
                                onMove = { id, to, done -> model.moveToken(map.campaign, id, to, done) },
                                drafts = model.drafts,
                                editNote = { change, done -> model.editNote(map.campaign, change, done) },
                                change = { command, done -> model.change(map.campaign, command, done) },
                                execute = { command, done -> model.execute(map.campaign, command, done) },
                                setImage = { from, command -> model.setImage(map.campaign, from, command) },
                                onNewPin = { name, color, from -> model.createPin(map.campaign, name, color, from) },
                                onPlaceMine = { done -> model.placeMyPin(map.campaign, done) },
                                table = { TableScreen(current, item, map.board, error == "busy", model::ask, guard) },
                                template = { back ->
                                    map.board?.let { board ->
                                        TemplateScreen(board.campaign, board.sheets, { model.replacingTemplate = it }, { model.pickTemplate(board.campaign, it) }, model::export, back)
                                    }
                                },
                            )
                            else -> Campaigns(
                                current,
                                onOpen = { target ->
                                    model.select(target.id)
                                    if (!target.gm && (target.hasCode || target.internet) && current.net?.campaign != target.id) {
                                        guard { model.ask { reconnect(target) } }
                                    }
                                },
                                onName = model::setName,
                                onCreate = model::createCampaign,
                                invited = model.invited,
                                onInvited = { model.invited = null },
                                onJoin = { code -> guard { model.join(code) } },
                                onLeave = model::leave,
                                onDelete = { id -> model.ask { Core.delete(id) } },
                                onRestore = model::restore,
                                export = model::export,
                                onCloud = model::cloud,
                                account = accountActions(signed, account),
                            )
                        }
                    }
                }
                AccountDialogs(account)
                if (replacing != null) {
                    Confirm("Substituir a campanha?", "Substituir", model::confirmRestore, model::cancelRestore) {
                        Text("Essa campanha já existe neste aparelho. O que há nela será trocado pelo conteúdo da cópia.")
                    }
                }
                model.replacingTemplate?.let { change ->
                    Confirm(change.title, "Substituir", { model.execute(change.campaign, change.command) {} }, { model.replacingTemplate = null }) {
                        Text("Os campos atuais da ficha serão substituídos.")
                    }
                }
                model.switching?.let { action ->
                    Confirm("Trocar de mesa?", "Trocar", action, { model.switching = null }) {
                        Text("A conexão com a mesa aberta agora será fechada.")
                    }
                }
            }
        }
    }
}
