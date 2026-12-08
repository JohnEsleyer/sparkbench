#include <Arduino.h>

void setup() {
    pinMode(13, OUTPUT);
    Serial.begin(9600);
    Serial.println("SparkBench Default Blink Ready");
}

void loop() {
    digitalWrite(13, HIGH);
    Serial.println("D13 HIGH");
    delay(500);
    digitalWrite(13, LOW);
    Serial.println("D13 LOW");
    delay(500);
}
