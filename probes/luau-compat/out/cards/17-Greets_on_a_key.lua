-- Made from this entity's Logic graph.

function update(self, dt)
    -- Key pressed
    local down1 = gabe.key("E")
    if down1 and not self._k1 then
        if (((gabe.distance(self, "#2" --[[Thing 2]])) < 2)) then
            local t5 = gabe.find("#2" --[[Thing 2]])
            if t5 then self.yaw = math.deg(math.atan(t5.x - self.x, t5.z - self.z)) end
            gabe.play(self, "Wave", false)
        else
        end
    end
    self._k1 = down1
end
