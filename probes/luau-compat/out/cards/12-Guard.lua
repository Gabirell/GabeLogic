-- Made from this entity's Logic graph.

function update(self, dt)
    -- Every frame
    if (gabe.sees(self, "#2" --[[Thing 2]], 10, 120)) then
        gabe.walk_to(self, "#2" --[[Thing 2]], 2.5)
    else
        self.move = nil
    end

    -- Sees
    local s6 = gabe.sees(self, "#2" --[[Thing 2]], 10, 120)
    if s6 and not self._s6 then
        gabe.show_text("Hey! Stop!", 2, "bottom", self.id)
        gabe.sound("beep", 1)
    elseif self._s6 and not s6 then
    end
    self._s6 = s6
end
