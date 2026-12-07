class Config(val outputDir: String) { // flag
  val direction = "up"

  fun load(msg: String, message: String): Int { // flag
    val tmp = 3 // flag
    val temporary = 4
    val itemCnt = 5 // flag
    return message.length + msg.length + temporary
  }
}

class Checker : DirectoryChecker {
  override fun isVcsDir(path: String): Boolean = path.isEmpty()

  override fun load(msg: String): Int = msg.length // flag

  fun isRootDir(path: String): Boolean = path.isEmpty() // flag
}
