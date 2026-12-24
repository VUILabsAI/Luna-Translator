package ai.vuilabs.luna.community.ui

import android.app.Application
import androidx.lifecycle.AndroidViewModel

/**
 * Owns the controller for as long as the screen exists, so that the workspace login and a
 * running session survive the activity being recreated, for example on rotation.
 */
class LunaCommunityViewModel(application: Application) : AndroidViewModel(application) {
    val controller = LunaCommunityController(application)

    override fun onCleared() {
        controller.destroy()
    }
}
