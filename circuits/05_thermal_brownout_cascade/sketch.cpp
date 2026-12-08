#include <Arduino.h>

void setup() {
    for (int p = 2; p <= 7; p++) {
        pinMode(p, OUTPUT);
    }
    Serial.begin(9600);
    Serial.println("05: Thermal Brownout Cascade");
}

void loop() {
    for (int p = 2; p <= 7; p++) {
        digitalWrite(p, HIGH);
        Serial.print("Enabled D");
        Serial.println(p);
        delay(400);
    }
    delay(1000);
}
