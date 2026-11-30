-- Made from this entity's Logic graph.

function on_hit(self, other, speed, part)
    -- Is hit
    self.hit_by = other
    self.hit_part = part
    if speed >= 2 and ("" == "" or string.find(part, "", 1, true)) then
        gabe.limp(self, ("#" .. self.id), ((self.hit_part or "")), 0.3, 20)
    end
end
