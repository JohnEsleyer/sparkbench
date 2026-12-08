#include <Arduino.h>

Servo myservo;

void setup() {
    myservo.attach(9);
    Serial.begin(9600);
    Serial.println("06: Servo Sweep Telemetry");
}

void loop() {
    for (int pos = 0; pos <= 180; pos += 10) {
        myservo.write(pos);
        Serial.print("Angle: ");
        Serial.println(pos);
        delay(80);
    }
    for (int pos = 180; pos >= 0; pos -= 10) {
        myservo.write(pos);
        Serial.print("Angle: ");
        Serial.println(pos);
        delay(80);
    }
}
