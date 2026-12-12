package com.carriez.flutter_hbb

import android.app.Activity
import android.content.Intent
import android.os.Bundle
import android.os.IBinder
import android.os.Parcel
import ffi.FFI
import kotlin.concurrent.thread

/** Installs the one-shot native credential before Flutter sees the connect URI. */
class DomuneCredentialActivity : Activity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    val target = intent.dataString
    val callback = intent.extras?.getBinder("org.domune.rustdesk.CREDENTIAL")
    intent.removeExtra("org.domune.rustdesk.CREDENTIAL")
    if (
      intent.action != "org.domune.rustdesk.CONNECT_CREDENTIAL" ||
        callback == null ||
        target == null ||
        !Regex("rustdesk://connect/127\\.0\\.0\\.1:[0-9]{1,5}").matches(target)
    ) {
      finish()
      return
    }
    val address = target.removePrefix("rustdesk://connect/")
    if (address.substringAfterLast(':').toInt() !in 1..65535) {
      finish()
      return
    }
    thread {
      val request = Parcel.obtain()
      val response = Parcel.obtain()
      var secret: ByteArray? = null
      var installed = false
      try {
        request.writeInterfaceToken("org.domune.rustdesk.credentials.v1")
        request.writeString(address)
        check(callback.transact(IBinder.FIRST_CALL_TRANSACTION, request, response, 0))
        response.readException()
        secret = response.createByteArray()
        check(secret != null && secret.isNotEmpty() && secret.size <= 4096)
        installed = FFI.installDomuneCredential(address, secret)
      } catch (_: Throwable) {
        // Fail closed; never log credential IPC contents or forward to Flutter.
      } finally {
        secret?.fill(0)
        request.recycle()
        response.recycle()
      }
      runOnUiThread {
        if (installed) {
          startActivity(
            Intent(Intent.ACTION_VIEW, android.net.Uri.parse(target))
              .setClass(this, MainActivity::class.java)
          )
        }
        finish()
      }
    }
  }
}
