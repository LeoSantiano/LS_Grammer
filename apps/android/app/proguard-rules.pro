# The Rust library calls these by name through JNI.
-keep class app.writiq.engine.Native { *; }
-keep interface app.writiq.engine.Native$* { *; }
-keep class * implements app.writiq.engine.Native$Progress { *; }
-keep class * implements app.writiq.engine.Native$TextSink { *; }
