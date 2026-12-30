package com.zodiacals.himalia

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            var showOpening by remember { mutableStateOf(true) }
            Box(modifier = Modifier.fillMaxSize().background(Color(0xFFF7F4EE)), contentAlignment = Alignment.Center) {
                if (showOpening) {
                    LaunchedEffect(Unit) { kotlinx.coroutines.delay(1500); showOpening = false }
                    Text("Himalia", style = MaterialTheme.typography.headlineLarge, color = Color(0xFF2B3D6B))
                } else {
                    Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        Text("Himalia v0.0.1", style = MaterialTheme.typography.headlineSmall)
                        Surface(shape = RoundedCornerShape(18.dp), color = Color(0xFFFDFBF7)) {
                            Text("18 Mailbox Presets · Paper & Pure UI", modifier = Modifier.padding(16.dp))
                        }
                    }
                }
            }
        }
    }
}
