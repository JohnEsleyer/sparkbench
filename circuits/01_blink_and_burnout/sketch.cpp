#include <Arduino.h>

void setup() {
    pinMode(13, OUTPUT);
    Serial.begin(9600);
    Serial.println("01: Blink & Burnout Test");
}

void loop() {
    digitalWrite(13, HIGH);
    Serial.println("LED ON");
    delay(600);
    digitalWrite(13, LOW);
    Serial.println("LED OFF");
    delay(600);
}
