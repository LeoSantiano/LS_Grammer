package app.writiq.ui

import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.writiq.R
import app.writiq.engine.Writiq
import java.util.Locale

/** The first screen: which English the writer uses, and the promise about their words. */
@Composable
fun Onboarding(onDone: (variety: String) -> Unit) {
    val colors = MaterialTheme.colorScheme
    var variety by remember {
        val country = Locale.getDefault().country
        mutableStateOf(Writiq.VARIETIES.firstOrNull { it.first.endsWith("-$country") }?.first ?: "en-US")
    }
    Column(Modifier.fillMaxSize().background(colors.background)) {
        Column(
            Modifier
                .fillMaxWidth()
                .background(Tokens.BrandGraphite)
                .statusBarsPadding()
                .padding(start = 24.dp, end = 24.dp, top = 28.dp, bottom = 26.dp),
        ) {
            // The reversed wordmark is the approved variant for dark backgrounds.
            Image(
                painterResource(app.writiq.R.drawable.writiq_wordmark_reverse),
                contentDescription = "Writiq",
                modifier = Modifier.height(54.dp).aspectRatio(720f / 247f),
            )
            Spacer(Modifier.height(14.dp))
            Text("Better writing. Without limits.", style = MaterialTheme.typography.titleMedium, color = Color.White.copy(alpha = 0.86f))
        }
        Column(
            Modifier
                .weight(1f)
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 24.dp),
        ) {
            Text("Which English do you write?", style = Heading.copy(fontSize = 22.sp), modifier = Modifier.padding(top = 24.dp, bottom = 4.dp))
            Hint("Writiq accepts the spelling and expressions of your English. You can change this later.")
            Spacer(Modifier.height(8.dp))
            Writiq.VARIETIES.forEach { (code, name) ->
                Row(
                    Modifier
                        .fillMaxWidth()
                        .selectable(selected = variety == code, role = Role.RadioButton) { variety = code }
                        .padding(vertical = 4.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    RadioButton(selected = variety == code, onClick = null)
                    Spacer(Modifier.width(12.dp))
                    Text(name, style = MaterialTheme.typography.bodyLarge)
                }
            }
            Row(Modifier.padding(top = 22.dp, bottom = 12.dp)) {
                Icon(painterResource(R.drawable.ic_shield), contentDescription = null, tint = colors.primary, modifier = Modifier.size(22.dp))
                Spacer(Modifier.width(12.dp))
                Text(
                    "Your writing stays on this phone. Writiq checks it here, with no account, no subscription and no internet connection.",
                    style = MaterialTheme.typography.bodyLarge,
                )
            }
            Hint(
                "Keyboard suggestions work offline without a download. If you want advanced rewrites later, you can choose a model in Settings and see its size before downloading.",
                Modifier.padding(bottom = 12.dp),
            )
        }
        Button(
            onClick = { onDone(variety) },
            modifier = Modifier
                .navigationBarsPadding()
                .padding(24.dp)
                .fillMaxWidth()
                .height(52.dp),
        ) { Text("Start writing", style = MaterialTheme.typography.titleMedium) }
    }
}
