-- Made from this entity's Logic graph.

function update(self, dt)
    -- Key pressed
    local down1 = gabe.key("E")
    if down1 and not self._k1 then
        if (((gabe.distance(self, "#2" --[[Thing 2]])) < 2)) then
            gabe.show_text("Hello", 3, "bottom", self.id)
        else
        end
    end
    self._k1 = down1
end
